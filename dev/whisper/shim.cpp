// Whisper on the phone's own processor: iOS does not allow background apps to use the graphics chip.
#include "whisper.h"
#include <algorithm>
#include <cstring>
#include <mutex>
#include <string>
#include <vector>
static whisper_context * ctx; static whisper_state * fast; static std::mutex lock;
extern "C" { int wh_threads = 4; volatile int wh_ane_failed = 0; }
// Once the app has the Neural Engine model ready, use it. Until then, or if it fails, the processor does the work.
extern "C" int wh_fast() { std::lock_guard<std::mutex> g(lock); if (ctx && !fast) fast = whisper_init_state(ctx); return fast != nullptr; }
static void quiet(ggml_log_level, const char *, void *) {}
extern "C" int wh_load(const char * model) {
    std::lock_guard<std::mutex> g(lock); if (ctx) return 1;
    whisper_log_set(quiet, nullptr);
    auto p = whisper_context_default_params(); p.use_gpu = false; p.flash_attn = true;
    ctx = whisper_init_from_file_with_params(model, p); return ctx != nullptr;
}
// 16 kHz mono samples to text. prompt lists names it should expect. Returns the chance that nobody spoke, or -1.
extern "C" float wh_text(const float * x, int n, const char * prompt, char * out, int cap) {
    std::lock_guard<std::mutex> g(lock); out[0] = 0; if (!ctx || n < 1600) return -1;
    std::vector<float> s(x, x + n); s.resize(std::max(n + 4800, 17600)); // it drops clips under a second
    auto p = whisper_full_default_params(WHISPER_SAMPLING_GREEDY);
    p.n_threads = wh_threads; p.language = "en"; p.no_timestamps = p.single_segment = p.suppress_nst = p.no_context = true;
    p.print_progress = p.print_realtime = p.print_timestamps = p.print_special = false;
    p.initial_prompt = prompt; p.greedy.best_of = 1; p.temperature_inc = 0.4f;
    p.audio_ctx = std::min(1500, std::max(512, (int) s.size() / 320 + 64)); // work only on the seconds spoken, not Whisper's usual 30
    std::string t; float none = 0;
    auto read = [&](int bad, int count, auto text, auto quietness) { for (int i = 0; !bad && i < count; i++) { t += text(i); none = std::max(none, quietness(i)); } return !bad; };
    bool ok = false; wh_ane_failed = 0;
    if (fast) {
        int bad = whisper_full_with_state(ctx, fast, p, s.data(), (int) s.size()) || wh_ane_failed;
        ok = read(bad, whisper_full_n_segments_from_state(fast), [](int i) { return whisper_full_get_segment_text_from_state(fast, i); }, [](int i) { return whisper_full_get_segment_no_speech_prob_from_state(fast, i); });
        if (!ok) { whisper_free_state(fast); fast = nullptr; }
    }
    if (!ok && !read(whisper_full(ctx, p, s.data(), (int) s.size()), whisper_full_n_segments(ctx), [](int i) { return whisper_full_get_segment_text(ctx, i); }, [](int i) { return whisper_full_get_segment_no_speech_prob(ctx, i); })) return -1;
    strncpy(out, t.c_str(), cap - 1); out[cap - 1] = 0; return none;
}
// An optional encoder we do not build; whisper.cpp only calls it when an environment variable is set.
struct whisper_aneforge_context;
extern "C" { whisper_aneforge_context * whisper_aneforge_init(const char *) { return nullptr; } void whisper_aneforge_free(whisper_aneforge_context *) {}
void whisper_aneforge_encode(whisper_aneforge_context *, int64_t, int64_t, const float *, float *) {} }
#ifdef __APPLE__
// Only the newest iOS has this C++ library function, and an app with a missing function will not start. Any good hash will do.
extern "C" __attribute__((visibility("hidden"))) size_t hash_memory(const void * p, size_t n) __asm__("__ZNSt3__113__hash_memoryEPKvm");
size_t hash_memory(const void * p, size_t n) { size_t h = 1469598103934665603u; for (size_t i = 0; i < n; i++) h = (h ^ ((const unsigned char *) p)[i]) * 1099511628211u; return h; }
#endif
