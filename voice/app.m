// Hey Phone: listens, recognises speech on the phone, passes commands to the brain, speaks replies.
// Built on Linux without Apple's SDK, so the few APIs used are declared here.
typedef _Bool BOOL; typedef unsigned long NSUInteger; typedef double NSTimeInterval;
typedef struct { double x, y, w, h; } Rect;
typedef struct { long location, length; } Range;
#define nil ((id)0)
#define YES 1
#define NO 0
__attribute__((objc_root_class)) @interface NSObject
+ (id)new; + (id)alloc; - (id)init;
- (void)performSelectorOnMainThread:(SEL)s withObject:(id)o waitUntilDone:(BOOL)w;
@end
@interface NSString : NSObject
+ (id)stringWithFormat:(id)f, ...; + (id)stringWithUTF8String:(const char *)s;
+ (id)stringWithContentsOfFile:(id)p encoding:(NSUInteger)e error:(id *)x;
- (BOOL)writeToFile:(id)p atomically:(BOOL)a encoding:(NSUInteger)e error:(id *)x;
- (const char *)UTF8String; - (id)initWithData:(id)d encoding:(NSUInteger)e; - (id)lowercaseString; - (NSUInteger)length; - (BOOL)isEqualToString:(id)s;
- (Range)rangeOfString:(id)s; - (BOOL)hasSuffix:(id)s; - (id)substringFromIndex:(NSUInteger)i; - (id)substringToIndex:(NSUInteger)i; - (id)dataUsingEncoding:(NSUInteger)e; - (id)stringByTrimmingCharactersInSet:(id)c;
- (id)stringByAppendingPathComponent:(id)s;
@end
@interface NSCharacterSet : NSObject + (id)alphanumericCharacterSet; - (id)invertedSet; @end
@interface NSData : NSObject + (id)dataWithBytes:(const void *)b length:(NSUInteger)n; - (const void *)bytes; - (NSUInteger)length; @end
@interface NSDictionary : NSObject + (id)dictionaryWithObject:(id)o forKey:(id)k; - (id)objectForKey:(id)k; - (id)allKeys; @end
@interface NSJSONSerialization : NSObject
+ (id)dataWithJSONObject:(id)o options:(NSUInteger)f error:(id *)e; + (id)JSONObjectWithData:(id)d options:(NSUInteger)f error:(id *)e;
@end
@interface NSError : NSObject - (id)localizedDescription; @end
@interface NSTimer : NSObject
+ (id)scheduledTimerWithTimeInterval:(double)t target:(id)o selector:(SEL)s userInfo:(id)i repeats:(BOOL)b; - (void)invalidate;
@end
@interface NSNotificationCenter : NSObject + (id)defaultCenter; - (void)addObserver:(id)o selector:(SEL)s name:(id)n object:(id)x; @end
@interface UIColor : NSObject + (id)colorWithRed:(double)r green:(double)g blue:(double)b alpha:(double)a; @end
@interface UIFont : NSObject + (id)systemFontOfSize:(double)s weight:(double)w; @end
@interface UIScreen : NSObject + (id)mainScreen; - (Rect)bounds; @end
@interface UIView : NSObject
- (id)initWithFrame:(Rect)r; - (void)setBackgroundColor:(id)c; - (void)addSubview:(id)v; - (void)setAutoresizingMask:(NSUInteger)m;
- (void)setText:(id)s; - (void)setTextColor:(id)c; - (void)setFont:(id)f; - (void)setNumberOfLines:(long)n; - (void)setTextAlignment:(long)a;
- (void)setEditable:(BOOL)b; - (id)text; - (void)scrollRangeToVisible:(Range)r; - (id)layer; - (void)setAccessibilityLabel:(id)s;
@end
@interface UILabel : UIView @end
@interface UITextView : UIView @end
@interface UIButton : UIView
+ (id)buttonWithType:(long)t; - (void)setFrame:(Rect)r; - (void)setTitle:(id)t forState:(NSUInteger)s;
- (void)setTitleColor:(id)c forState:(NSUInteger)s; - (id)titleLabel; - (void)addTarget:(id)t action:(SEL)a forControlEvents:(NSUInteger)e;
@end
@interface CALayer : NSObject - (void)setCornerRadius:(double)r; @end
@interface UIViewController : NSObject - (UIView *)view; @end
@interface UIWindow : UIView - (void)setRootViewController:(id)c; - (void)makeKeyAndVisible; @end
@interface UIResponder : NSObject @end
@interface AVAudioSession : NSObject
+ (id)sharedInstance; - (BOOL)setCategory:(id)c mode:(id)m options:(NSUInteger)o error:(id *)e; - (BOOL)setActive:(BOOL)a error:(id *)e;
- (void)requestRecordPermission:(void (^)(BOOL))b;
@end
@interface AVAudioFormat : NSObject - (double)sampleRate; @end
@interface AVAudioPCMBuffer : NSObject - (float *const *)floatChannelData; - (unsigned)frameLength; @end
@interface AVAudioNode : NSObject
- (id)outputFormatForBus:(NSUInteger)b; - (void)removeTapOnBus:(NSUInteger)b;
- (void)installTapOnBus:(NSUInteger)b bufferSize:(unsigned)n format:(id)f block:(void (^)(id, id))k;
@end
@interface AVAudioEngine : NSObject - (AVAudioNode *)inputNode; - (void)prepare; - (BOOL)startAndReturnError:(id *)e; - (void)stop; @end
@interface AVSpeechUtterance : NSObject + (id)speechUtteranceWithString:(id)s; @end
@interface AVSpeechSynthesizer : NSObject - (void)setDelegate:(id)d; - (void)speakUtterance:(id)u; - (BOOL)stopSpeakingAtBoundary:(long)b; @end
@interface SFTranscription : NSObject - (id)formattedString; @end
@interface SFSpeechRecognitionResult : NSObject - (SFTranscription *)bestTranscription; - (BOOL)isFinal; @end
@interface SFSpeechAudioBufferRecognitionRequest : NSObject
- (void)setShouldReportPartialResults:(BOOL)b; - (void)setRequiresOnDeviceRecognition:(BOOL)b; - (void)setContextualStrings:(id)a; - (void)appendAudioPCMBuffer:(id)b; - (void)endAudio;
@end
@interface SFSpeechRecognitionTask : NSObject - (void)cancel; @end
@interface SFSpeechRecognizer : NSObject
+ (void)requestAuthorization:(void (^)(long))b; - (BOOL)supportsOnDeviceRecognition; - (BOOL)isAvailable;
- (id)recognitionTaskWithRequest:(id)r resultHandler:(void (^)(SFSpeechRecognitionResult *, NSError *))b;
@end
@interface NSArray : NSObject - (NSUInteger)count; - (id)objectAtIndex:(NSUInteger)i; + (id)arrayWithObject:(id)o; @end
@interface NSMutableArray : NSArray + (id)array; - (void)addObject:(id)o; @end
@interface NSNumber : NSObject + (id)numberWithDouble:(double)d; @end
@interface NSURL : NSObject + (id)fileURLWithPath:(id)p; + (id)URLWithString:(id)s; @end
@interface NSData (B64) + (id)dataWithContentsOfFile:(id)p; - (id)base64EncodedStringWithOptions:(NSUInteger)o; - (BOOL)writeToFile:(id)p atomically:(BOOL)a; @end
@interface UIImage : NSObject + (id)imageWithContentsOfFile:(id)p; - (void)drawInRect:(Rect)r; @end
@interface VNRequest : NSObject - (void)setUsesCPUOnly:(BOOL)b; - (NSArray *)results; @end
@interface VNRecognizeTextRequest : VNRequest - (void)setRecognitionLevel:(long)l; - (void)setUsesLanguageCorrection:(BOOL)b; @end
@interface VNRecognizedText : NSObject - (id)string; @end
@interface VNRecognizedTextObservation : NSObject - (NSArray *)topCandidates:(NSUInteger)n; - (Rect)boundingBox; @end
@interface VNImageRequestHandler : NSObject - (id)initWithURL:(id)u options:(id)o; - (BOOL)performRequests:(id)r error:(id *)e; @end
typedef struct { double w, h; } Size;
extern void UIGraphicsBeginImageContextWithOptions(Size, BOOL, double); extern id UIGraphicsGetImageFromCurrentImageContext(void); extern void UIGraphicsEndImageContext(void);
extern NSData *UIImageJPEGRepresentation(id, double);
@interface NSMutableURLRequest : NSObject + (id)requestWithURL:(id)u; - (void)setHTTPMethod:(id)m; - (void)setHTTPBody:(id)d; - (void)setTimeoutInterval:(double)t; - (void)setValue:(id)v forHTTPHeaderField:(id)f; @end
@interface NSURLSessionTask : NSObject - (void)resume; @end
@interface NSURLSession : NSObject + (id)sharedSession; - (NSURLSessionTask *)dataTaskWithURL:(id)u completionHandler:(void (^)(NSData *, id, NSError *))h; - (NSURLSessionTask *)dataTaskWithRequest:(id)q completionHandler:(void (^)(NSData *, id, NSError *))h; @end
@interface NSURLSession (Files) - (NSURLSessionTask *)downloadTaskWithURL:(id)u completionHandler:(void (^)(id, id, NSError *))h; @end
@interface NSFileManager : NSObject + (id)defaultManager; - (BOOL)fileExistsAtPath:(id)p; - (BOOL)removeItemAtPath:(id)p error:(id *)e; - (BOOL)moveItemAtURL:(id)a toURL:(id)b error:(id *)e; @end
extern id NSHomeDirectory(void); extern void AudioServicesPlaySystemSound(unsigned); extern void *malloc(unsigned long); extern void free(void *); extern double sin(double), cos(double);
extern int wh_load(const char *), wh_fast(void), wh_threads; extern volatile int wh_ane_failed;
@interface NSNumber (Long) + (id)numberWithLong:(long)n; - (long)longValue; @end
@interface MLModelConfiguration : NSObject - (void)setComputeUnits:(long)u; @end
@interface MLMultiArray : NSObject - (id)initWithShape:(id)s dataType:(long)t error:(id *)e; - (void *)dataPointer; - (NSArray *)strides; - (NSArray *)shape; - (long)dataType; @end
@interface MLFeatureValue : NSObject - (MLMultiArray *)multiArrayValue; @end
@interface MLDictionaryFeatureProvider : NSObject - (id)initWithDictionary:(id)d error:(id *)e; - (MLFeatureValue *)featureValueForName:(id)n; @end
@interface MLModel : NSObject + (id)modelWithContentsOfURL:(id)u configuration:(id)c error:(id *)e; - (MLDictionaryFeatureProvider *)predictionFromFeatures:(id)f error:(id *)e; @end
extern void *memcpy(void *, const void *, unsigned long); extern float wh_text(const float *, int, const char *, char *, int); extern int pc_simple(const char *);
extern int UIApplicationMain(int, char **, id, id);
typedef struct dispatch_queue_s *queue_t; extern struct dispatch_queue_s _dispatch_main_q;
extern void dispatch_async(queue_t, void (^)(void)); extern void dispatch_after(unsigned long, queue_t, void (^)(void)); extern unsigned long dispatch_time(unsigned long, long);
extern double CFAbsoluteTimeGetCurrent(void);
extern int socket(int, int, int), setsockopt(int, int, int, const void *, unsigned), bind(int, const void *, unsigned), listen(int, int), accept(int, void *, void *), close(int);
extern long recv(int, void *, unsigned long, int), send(int, const void *, unsigned long, int);
extern int pthread_create(void **, const void *, void *(*)(void *), void *); extern int pthread_detach(void *);
extern void arc4random_buf(void *, unsigned long); extern int snprintf(char *, unsigned long, const char *, ...); extern int strcmp(const char *, const char *);
extern int pc_tunnel_start(const unsigned char *, const unsigned char *, unsigned short); extern void pc_probe(char *, unsigned long); extern void pc_run(const char *, const char *, char *, unsigned long);
extern queue_t dispatch_get_global_queue(long, unsigned long);
extern int usleep(unsigned);
extern void pc_host(const char *, const char *, char *(*)(int, const char *, const char *)); extern int pc_ready(void); extern void pc_partial(const char *), pc_command(const char *), pc_stop(void);
extern id dispatch_semaphore_create(long); extern long dispatch_semaphore_wait(id, unsigned long), dispatch_semaphore_signal(id); extern id dispatch_queue_create(const char *, id); extern char *strdup(const char *);
#define ON(q, ...) dispatch_async((__bridge queue_t)(q), __VA_ARGS__)
#define MAIN(...) dispatch_async(&_dispatch_main_q, __VA_ARGS__)
#define UTF8 4

@interface HeyPhone : UIResponder
@property(atomic, strong) SFSpeechAudioBufferRecognitionRequest *request;
- (void)got:(NSString *)line; - (void)linked:(BOOL)on; - (id)think:(NSString *)path note:(NSString *)n; - (id)jpeg:(NSString *)path; - (id)post:(NSString *)body to:(NSString *)to; - (id)waitAnswer; - (void)say:(NSString *)s;
@end
#define RING 1536000  // the last 32 seconds or more of sound, kept only in memory
static float ring[RING]; static volatile long wrote; static volatile double hz = 48000;
#define MODEL @"Documents/ggml-small.en-q5_1.bin"
static HeyPhone *app; static char token[33]; static volatile int peer = -1; static volatile float loudness;  // 0 means iOS is blocking the microphone

static BOOL readLine(int s, char *b, int n) {  // one line; false when closed or too long
  for (int i = 0; i < n - 1;) { if (recv(s, b + i, 1, 0) != 1) return NO; if (b[i] == '\n') { b[i] = 0; return YES; } i++; }
  return NO;
}
static void *server(void *_) {
  struct { unsigned char len, fam; unsigned short port; unsigned flow; unsigned char addr[16]; unsigned scope; } a = {28, 30, __builtin_bswap16(8766)};
  int on = 1, s = socket(30, 1, 0); setsockopt(s, 0xffff, 4, &on, 4);
  if (bind(s, &a, 28) || listen(s, 1)) { [app performSelectorOnMainThread:@selector(note:) withObject:@"Port 8766 is busy" waitUntilDone:NO]; return 0; }
  static char b[65536];
  for (;;) {
    int c = accept(s, 0, 0); if (c < 0) continue;
    setsockopt(c, 0xffff, 0x1022, &on, 4);  // no SIGPIPE
    int idle = 5, two = 2; setsockopt(c, 0xffff, 8, &on, 4); setsockopt(c, 6, 0x10, &idle, 4); setsockopt(c, 6, 0x101, &two, 4); setsockopt(c, 6, 0x102, &two, 4);  // notice within 10 s when the laptop vanishes
    long tv[2] = {5, 0}; setsockopt(c, 0xffff, 0x1006, tv, 16);
    if (!readLine(c, b, 64) || strcmp(b, token)) { close(c); continue; }
    tv[0] = 0; setsockopt(c, 0xffff, 0x1006, tv, 16);
    peer = c; [app linked:YES];
    while (readLine(c, b, sizeof b)) { @autoreleasepool { [app got:[NSString stringWithUTF8String:b]]; } }
    peer = -1; close(c); [app linked:NO];
  }
}

// Text on a picture as JSON [[text, x, y]], positions 0..1 from the top left.
static NSString *readText(NSString *path) {
  VNRecognizeTextRequest *r = [VNRecognizeTextRequest new]; [r setRecognitionLevel:0]; [r setUsesLanguageCorrection:NO];
  VNImageRequestHandler *h = [[VNImageRequestHandler alloc] initWithURL:[NSURL fileURLWithPath:path] options:[NSDictionary new]];
  if (![h performRequests:[NSArray arrayWithObject:r] error:0]) {  // iOS can refuse the graphics chip in the background
    r = [VNRecognizeTextRequest new]; [r setRecognitionLevel:0]; [r setUsesLanguageCorrection:NO]; [r setUsesCPUOnly:YES];
    h = [[VNImageRequestHandler alloc] initWithURL:[NSURL fileURLWithPath:path] options:[NSDictionary new]];
    if (![h performRequests:[NSArray arrayWithObject:r] error:0]) return nil;
  }
  NSMutableArray *out = [NSMutableArray array]; NSArray *all = [r results];
  for (NSUInteger i = 0; i < [all count]; i++) {
    VNRecognizedTextObservation *o = [all objectAtIndex:i]; NSArray *c = [o topCandidates:1]; if (![c count]) continue;
    Rect b = [o boundingBox]; NSMutableArray *w = [NSMutableArray array]; [w addObject:[(VNRecognizedText *)[c objectAtIndex:0] string]];
    [w addObject:[NSNumber numberWithDouble:b.x + b.w / 2]]; [w addObject:[NSNumber numberWithDouble:1 - b.y - b.h / 2]]; [out addObject:w];
  }
  NSData *d = [NSJSONSerialization dataWithJSONObject:out options:0 error:0];
  return [[NSString alloc] initWithData:d encoding:UTF8];
}
static char *host(int kind, const char *a, const char *b) {  // called by the brain
  @autoreleasepool {
    NSString *s = [NSString stringWithUTF8String:a], *r = nil;
    if (kind == 0) r = readText(s); else if (kind == 1) r = [app think:s note:[NSString stringWithUTF8String:b]];
    else if (kind == 2) [app got:s];
    else if (kind == 4) r = [app post:[NSString stringWithUTF8String:b] to:s]; else if (kind == 5) r = [app jpeg:s]; else r = [app waitAnswer];
    return r ? strdup([r UTF8String]) : 0;
  }
}

// Whisper's listening half on the Neural Engine. whisper.cpp calls these three.
static MLModel *ane; static double aneTime;
void *whisper_coreml_init(const char *p) { return ane ? (void *)1 : 0; }
void whisper_coreml_free(void *c) {}
void whisper_coreml_encode(const void *c, long frames, long bands, float *mel, float *out) { @autoreleasepool {
  double t = CFAbsoluteTimeGetCurrent(); wh_ane_failed = 1;
  NSMutableArray *shape = [NSMutableArray array]; [shape addObject:[NSNumber numberWithLong:1]]; [shape addObject:[NSNumber numberWithLong:bands]]; [shape addObject:[NSNumber numberWithLong:3000]];
  MLMultiArray *in = [[MLMultiArray alloc] initWithShape:shape dataType:65568 error:0]; float *x = [in dataPointer]; if (!x || frames > 3000) return;
  float low = mel[0]; for (long i = 0; i < frames * bands; i++) if (mel[i] < low) low = mel[i];  // silence, for the rest of its fixed 30 seconds
  for (long b = 0; b < bands; b++) for (long i = 0; i < 3000; i++) x[b * 3000 + i] = i < frames ? mel[b * frames + i] : low;
  id give = [[MLDictionaryFeatureProvider alloc] initWithDictionary:[NSDictionary dictionaryWithObject:in forKey:@"logmel_data"] error:0];
  MLMultiArray *got = [[[ane predictionFromFeatures:give error:0] featureValueForName:@"output"] multiArrayValue]; const float *y = [got dataPointer]; NSArray *sh = [got shape], *st = [got strides];
  if (!y || [got dataType] != 65568 || [sh count] != 3 || [[st objectAtIndex:2] longValue] != 1) return;
  long rows = [[sh objectAtIndex:1] longValue], wide = [[sh objectAtIndex:2] longValue], skip = [[st objectAtIndex:1] longValue];
  if (rows < frames / 2) return;
  for (long r = 0; r < frames / 2; r++) memcpy(out + r * wide, y + r * skip, wide * 4);
  wh_ane_failed = 0; aneTime = CFAbsoluteTimeGetCurrent() - t; } }

// The words in a stretch of the ring, from Whisper on this phone. nil when it heard none.
static NSString *transcribe(long from, long to) {
  if (to - from > hz * 28) from = to - hz * 28; if (from < 0) from = 0;
  double step = hz / 16000; int n = (to - from) / step, half = step * 8; if (n < 1600 || half < 1 || half > 60) return nil;
  float *x = malloc(n * 4ul), k[121], sum = 0; char out[1200];
  for (int j = -half; j <= half; j++) { double t = 3.14159265358979 * j / step; sum += k[j + half] = (j ? sin(t) / t : 1) * (.5 + .5 * cos(3.14159265358979 * j / (half + 1))); }  // removes what 16 kHz can't hold
  for (int i = 0; i < n; i++) { long c = from + i * step; float y = 0; for (int j = -half; j <= half; j++) { long at = c + j; if (at >= 0 && at < to) y += ring[at % RING] * k[j + half]; } x[i] = y / sum; }
  float none = wh_text(x, n, "Jarvis, open TikTok. Jarvis, make this video 2x speed. Hey Jarvis, search on Instagram, YouTube, Snapchat, Spotify.", out, sizeof out); free(x);
  return none < 0 || none > .6 || !out[0] ? nil : [NSString stringWithUTF8String:out];
}

@implementation HeyPhone {
  id hearQ, names; NSString *better; int gen; BOOL whisper, due, muted; long since; UIButton *voiceButton;
  id brainQ, thoughtSem, answerSem; NSString *thought, *answer; volatile BOOL local, awaiting, running;
  UIWindow *window; UILabel *status; UITextView *log; UIButton *button;
  AVAudioEngine *engine; SFSpeechRecognizer *speech; SFSpeechRecognitionTask *task; AVSpeechSynthesizer *voice; NSTimer *quiet;
  NSString *partial; int round; BOOL on, talking, busy, link; double openUntil;
}
@synthesize request;
- (void)note:(NSString *)s { [log setText:[NSString stringWithFormat:@"%@%@\n\n", [log text], s]]; [log scrollRangeToVisible:(Range){(long)[[log text] length] - 1, 1}]; }
- (void)show { [status setText:!on ? @"Paused" : !link && !local ? @"Waiting for the laptop or the WireGuard tunnel" : busy ? @"Working… say “stop” to cancel" : @"Say “Jarvis…”"]; [button setTitle:on ? @"Pause" : @"Start listening" forState:0]; }
- (void)hush:(BOOL)y { muted = y; [voiceButton setTitle:y ? @"Voice replies: off" : @"Voice replies: on" forState:0]; if (y) [voice stopSpeakingAtBoundary:0]; [y ? @"off" : @"on" writeToFile:[NSHomeDirectory() stringByAppendingPathComponent:@"Documents/voice.txt"] atomically:YES encoding:UTF8 error:0]; }
- (void)voiceTapped { [self hush:!muted]; }
- (void)loadWhisper {  // get the speech model once, then keep it ready
  NSString *p = [NSHomeDirectory() stringByAppendingPathComponent:MODEL];
  if ([[NSFileManager defaultManager] fileExistsAtPath:p]) { ON(hearQ, ^{
      int ok = wh_load([p UTF8String]); if (!ok) [[NSFileManager defaultManager] removeItemAtPath:p error:0];
      MAIN(^{ self->whisper = ok; [self note:ok ? @"Whisper is ready." : @"The Whisper file was damaged. Reopen the app to download it again."]; });
      if (ok) dispatch_async(dispatch_get_global_queue(0, 0), ^{  // the first time, iOS needs a while to prepare the Neural Engine model
        MLModelConfiguration *c = [MLModelConfiguration new]; [c setComputeUnits:3]; NSError *e = nil;  // processor and Neural Engine: background apps may not use the graphics chip
        ane = [MLModel modelWithContentsOfURL:[NSURL fileURLWithPath:[NSHomeDirectory() stringByAppendingPathComponent:@"Documents/ggml-small.en-encoder.mlmodelc"]] configuration:c error:&e];
        BOOL y = ane && wh_fast(); MAIN(^{ [self note:y ? @"Whisper now runs on the Neural Engine." : [NSString stringWithFormat:@"Whisper runs on the main processor: %@", [e localizedDescription]]]; }); }); }); return; }
  [self note:@"Downloading Whisper for better hearing (190 MB)…"];
  [[[NSURLSession sharedSession] downloadTaskWithURL:[NSURL URLWithString:@"https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-small.en-q5_1.bin"] completionHandler:^(id at, id r, NSError *e) {
    BOOL ok = at && [[NSFileManager defaultManager] moveItemAtURL:at toURL:[NSURL fileURLWithPath:p] error:0]; MAIN(^{ if (ok) [self loadWhisper]; else [self note:@"Whisper did not download. Using Apple's speech for now."]; }); }] resume];
}
- (void)linked:(BOOL)y { MAIN(^{ self->link = y; if (!self->running) self->busy = NO; if (!y) dispatch_semaphore_signal(self->thoughtSem); [self show]; }); }
- (void)tell:(NSString *)k value:(id)v {
  int c = peer; if (c < 0) return;
  NSData *d = [NSJSONSerialization dataWithJSONObject:[NSDictionary dictionaryWithObject:v forKey:k] options:0 error:0];
  @synchronized(self) {
    const char *p = [d bytes]; NSUInteger n = [d length];
    while (n) { long k = send(c, p, n, 0); if (k <= 0) return; p += k; n -= k; }
    send(c, "\n", 1, 0);
  }
}
- (id)jpeg:(NSString *)path {
  UIImage *im = [UIImage imageWithContentsOfFile:path]; if (!im) return nil;
  UIGraphicsBeginImageContextWithOptions((Size){500, 1086}, YES, 1); [im drawInRect:(Rect){0, 0, 500, 1086}];
  NSString *jpg = [UIImageJPEGRepresentation(UIGraphicsGetImageFromCurrentImageContext(), .7) base64EncodedStringWithOptions:0]; UIGraphicsEndImageContext(); return jpg;
}
- (id)think:(NSString *)path note:(NSString *)n {  // the laptop's AI, when it is connected
  if (peer < 0) return nil;
  NSString *jpg = [self jpeg:path]; if (!jpg) return nil;
  NSMutableArray *q = [NSMutableArray array]; [q addObject:n]; [q addObject:jpg];
  while (!dispatch_semaphore_wait(thoughtSem, 0)) {} thought = nil; [self tell:@"think" value:q];
  dispatch_semaphore_wait(thoughtSem, dispatch_time(0, [n rangeOfString:@"The whole list, "].length ? 26000000000 : 9000000000)); return thought;
}
- (id)post:(NSString *)body to:(NSString *)to {  // to is "URL KEY"; nil when the service can't be reached
  Range sp = [to rangeOfString:@" "]; if (!sp.length) return nil;
  NSMutableURLRequest *q = [NSMutableURLRequest requestWithURL:[NSURL URLWithString:[to substringToIndex:sp.location]]];
  [q setHTTPMethod:@"POST"]; BOOL big = [body rangeOfString:@"The whole list, "].length || [body rangeOfString:@"You choose rows from part"].length; [q setTimeoutInterval:big ? 25 : 7]; [q setHTTPBody:[body dataUsingEncoding:UTF8]];
  [q setValue:@"application/json" forHTTPHeaderField:@"Content-Type"]; [q setValue:[NSString stringWithFormat:@"Bearer %@", [to substringFromIndex:sp.location + 1]] forHTTPHeaderField:@"Authorization"];
  __block NSString *out = nil; id sem = dispatch_semaphore_create(0);
  [[[NSURLSession sharedSession] dataTaskWithRequest:q completionHandler:^(NSData *d, id r, NSError *e) { if (d && !e) out = [[NSString alloc] initWithData:d encoding:UTF8]; dispatch_semaphore_signal(sem); }] resume];
  dispatch_semaphore_wait(sem, dispatch_time(0, big ? 26000000000 : 8000000000)); return out;  // a stalled service gives way to the next one
}
- (id)waitAnswer {
  while (!dispatch_semaphore_wait(answerSem, 0)) {} answer = nil; awaiting = YES;
  dispatch_semaphore_wait(answerSem, dispatch_time(0, 45000000000)); awaiting = NO; return answer ? answer : @"no answer";
}
- (void)cancel { [self note:@"You: stop"]; if (running) { pc_stop(); dispatch_semaphore_signal(answerSem); } else [self tell:@"stop" value:@"1"]; }
- (void)awake {  // free cloud hosts sleep after 15 idle minutes, so call ours every 10
  NSString *ai = [NSString stringWithContentsOfFile:[NSHomeDirectory() stringByAppendingPathComponent:@"Documents/ai.txt"] encoding:UTF8 error:0];
  Range at = [ai rangeOfString:@".onrender.com/"]; if (!ai || !at.length) return;
  NSString *up = [ai substringToIndex:at.location + at.length - 1]; Range from; while ((from = [up rangeOfString:@"https://"]).length) up = [up substringFromIndex:from.location + from.length];
  [[[NSURLSession sharedSession] dataTaskWithURL:[NSURL URLWithString:[NSString stringWithFormat:@"https://%@/api/ping", up]] completionHandler:^(NSData *d, id q, NSError *e) {}] resume];
}
- (void)check:(id)t { static int beats; if (!(beats++ % 60)) [self awake]; if (!running) ON(brainQ, ^{ BOOL y = pc_ready(); if (y != self->local) { self->local = y; MAIN(^{ [self show]; }); } }); }
- (void)run:(NSString *)cmd { running = YES; ON(brainQ, ^{ @autoreleasepool { pc_command([cmd UTF8String]); } self->running = NO; }); }
- (void)got:(NSString *)line {
  const char *u = [line UTF8String]; NSUInteger n = 0; while (u[n]) n++;
  NSDictionary *m = [NSJSONSerialization JSONObjectWithData:[NSData dataWithBytes:u length:n] options:0 error:0];
  NSString *s = [m objectForKey:@"say"], *t = [m objectForKey:@"status"]; BOOL done = [m objectForKey:@"done"] != nil, ask = [m objectForKey:@"ask"] != nil;
  if ([m objectForKey:@"thought"]) { thought = [m objectForKey:@"thought"]; dispatch_semaphore_signal(thoughtSem); return; }
  if ([m objectForKey:@"apps"]) { [[NSJSONSerialization dataWithJSONObject:[m objectForKey:@"apps"] options:0 error:0] writeToFile:[NSHomeDirectory() stringByAppendingPathComponent:@"Documents/apps.json"] atomically:YES]; return; }
  if ([m objectForKey:@"test"]) { NSString *c = [m objectForKey:@"test"]; MAIN(^{ if (self->running) [self cancel]; if (![c length]) return; self->busy = YES; [self show]; [self run:c]; }); return; }
  NSString *core = [m objectForKey:@"core"];
  if (core) { dispatch_async(dispatch_get_global_queue(0, 0), ^{
    char r[600]; double t = CFAbsoluteTimeGetCurrent(); id home = NSHomeDirectory();
    if ([core isEqualToString:@"shot"]) pc_run([[home stringByAppendingPathComponent:@"Documents/pairing.plist"] UTF8String], [[NSString stringWithFormat:@"shot %@/tmp/screen.png", home] UTF8String], r, 600);
    else pc_run([[home stringByAppendingPathComponent:@"Documents/pairing.plist"] UTF8String], [core UTF8String], r, 600);
    [self tell:@"core" value:[NSString stringWithFormat:@"%.3fs %s", CFAbsoluteTimeGetCurrent() - t, r]]; }); return; }
  if ([m objectForKey:@"probe"]) { dispatch_async(dispatch_get_global_queue(0, 0), ^{ char r[600]; pc_probe(r, 600); [self tell:@"probe" value:[NSString stringWithUTF8String:r]]; }); return; }
  if ([m objectForKey:@"threads"]) { wh_threads = (int)[[m objectForKey:@"threads"] longValue]; return; }
  if ([m objectForKey:@"whisper"]) {  // test: read a sound file of 16 kHz floats
    NSString *f = [NSHomeDirectory() stringByAppendingPathComponent:[m objectForKey:@"whisper"]];
    ON(hearQ, ^{ NSData *d = [NSData dataWithContentsOfFile:f]; char o[1200]; double t = CFAbsoluteTimeGetCurrent(); aneTime = 0; float none = wh_text([d bytes], (int)([d length] / 4), "Jarvis, open TikTok. Jarvis, make this video 2x speed. Hey Jarvis, search on Instagram, YouTube, Snapchat, Spotify.", o, sizeof o);
      [self tell:@"whisper" value:[NSString stringWithFormat:@"%.2fs (Neural Engine %.2fs) none=%.2f %s", CFAbsoluteTimeGetCurrent() - t, aneTime, none, o]]; }); return; }
  if ([m objectForKey:@"mic"]) { [self tell:@"mic" value:[NSString stringWithFormat:@"%.6f", loudness]]; return; }
  if (peer >= 0 && (s || done)) [self tell:@"log" value:s ? s : t ? t : @""];
  MAIN(^{
    if (t) [self note:[NSString stringWithFormat:@"· %@", t]];
    if (done || ask) self->busy = NO;
    if (ask) self->openUntil = CFAbsoluteTimeGetCurrent() + 45;  // only an answer needs no wake phrase: a video playing nearby talks too
    if (s) { if (self->muted && !ask) [self note:s]; else [self say:s]; }
    [self show];
  });
}
- (void)say:(NSString *)s {
  [self note:s]; talking = YES; [self endRound]; [voice speakUtterance:[AVSpeechUtterance speechUtteranceWithString:s]];
}
- (void)speechSynthesizer:(id)v didFinishSpeechUtterance:(id)u { MAIN(^{ self->talking = NO; if (self->openUntil > 0) self->openUntil = CFAbsoluteTimeGetCurrent() + (self->awaiting ? 45 : 10); [self beginRound]; }); }
- (void)speechSynthesizer:(id)v didCancelSpeechUtterance:(id)u { [self speechSynthesizer:v didFinishSpeechUtterance:u]; }

- (NSString *)command:(NSString *)text woke:(BOOL *)woken {  // the words meant for us, or nil: those stay on the phone
  NSString *low = [text lowercaseString], *cmd = nil; NSCharacterSet *junk = [[NSCharacterSet alphanumericCharacterSet] invertedSet];
  id wake[] = {@"jarvis", @"jervis", @"jarvus", @"jarvas"};
  for (int i = 0; i < 4 && !cmd; i++) { Range r = [low rangeOfString:wake[i]]; if (r.length && r.location < 12) cmd = [text substringFromIndex:r.location + r.length]; }
  *woken = cmd != nil;
  if (!cmd && (busy || CFAbsoluteTimeGetCurrent() < openUntil)) cmd = text;
  return [cmd stringByTrimmingCharactersInSet:junk];
}
- (void)hearing:(NSString *)text {  // still talking: let the brain get ahead, and wait less once there is a command
  BOOL woke; NSString *cmd = [self command:text woke:&woke];
  if (cmd && !busy && !awaiting) { if (local) ON(brainQ, ^{ @autoreleasepool { pc_partial([cmd UTF8String]); } }); else if (peer >= 0) [self tell:@"partial" value:cmd]; }
  gen++; better = nil; due = NO; [quiet invalidate];
  BOOL plain = !whisper || busy || awaiting || ![cmd length] || pc_simple([cmd UTF8String]);  // short and certain: no need to wait or listen twice
  quiet = [NSTimer scheduledTimerWithTimeInterval:![cmd length] ? 1.2 : busy || awaiting ? .5 : plain ? .7 : .5 target:self selector:plain ? @selector(silence:) : @selector(paused:) userInfo:nil repeats:NO];
}
- (void)paused:(id)t {  // Whisper starts at the first pause, so its text is ready once the user is really finished
  int mine = gen; long from = since, to = wrote; ON(hearQ, ^{ if (mine != self->gen) return; NSString *s = transcribe(from, to); MAIN(^{ if (mine != self->gen) return; self->better = s ? s : self->partial; if (self->due) [self silence:nil]; }); });
  NSString *low = [partial lowercaseString]; BOOL more = NO; id open[] = {@" and", @" then", @" the", @" to", @" my", @" of", @" with", @" for", @" that", @" on", @" in", @" a", @" from", @" add", @" using", @" um", @" uh"};
  for (int i = 0; i < 17; i++) if ([low hasSuffix:open[i]]) more = YES;  // nobody ends a request there
  quiet = [NSTimer scheduledTimerWithTimeInterval:more ? 2.2 : .8 target:self selector:@selector(waited:) userInfo:nil repeats:NO];
}
- (void)waited:(id)t {
  if (better) { [self silence:nil]; return; }
  due = YES; quiet = [NSTimer scheduledTimerWithTimeInterval:4 target:self selector:@selector(silence:) userInfo:nil repeats:NO];  // never wait on Whisper for long
}
- (void)heard:(NSString *)text {
  BOOL woke; NSString *cmd = [self command:text woke:&woke], *low = [cmd lowercaseString];
  if (!cmd) return;
  id off[] = {@"voice off", @"turn your voice off", @"turn off your voice", @"turn the voice off", @"turn off the voice", @"turn off voice replies", @"mute yourself", @"stop talking", @"be quiet"}, back[] = {@"voice on", @"turn your voice on", @"turn on your voice", @"turn the voice on", @"turn on the voice", @"turn on voice replies", @"unmute yourself", @"start talking", @"talk to me"};
  if (!awaiting) for (int i = 0; i < 9; i++) { if ([low isEqualToString:off[i]]) { [self hush:YES]; openUntil = 0; return; } if ([low isEqualToString:back[i]]) { [self hush:NO]; openUntil = 0; [self say:@"Voice on."]; return; } }
  if (busy) {
    if (woke || [low isEqualToString:@"stop"] || [low isEqualToString:@"cancel"]) { if ([low isEqualToString:@"stop"] || [low isEqualToString:@"cancel"]) [self cancel]; }
    return;
  }
  if (![cmd length]) { openUntil = CFAbsoluteTimeGetCurrent() + 10; if (muted) AudioServicesPlaySystemSound(1113); else [self say:@"Yes?"]; return; }
  [self note:[NSString stringWithFormat:@"You: %@", cmd]]; openUntil = 0;
  if (awaiting) { if ([low isEqualToString:@"stop"] || [low isEqualToString:@"cancel"]) [self cancel]; else { answer = cmd; dispatch_semaphore_signal(answerSem); } busy = YES; [self show]; return; }
  busy = YES; [self show];
  if (local) { [self run:cmd]; return; }
  if (peer >= 0) { [self tell:@"heard" value:cmd]; return; }
  ON(brainQ, ^{  // the last check may be old: look again now, the tunnel can need a moment after opening the app
    BOOL y = NO; for (int i = 0; i < 4 && !y; i++) { if (i) usleep(700000); y = pc_ready(); }
    self->local = y;
    MAIN(^{ if (y) { [self run:cmd]; return; } self->busy = NO; [self show]; [self say:@"I can't reach the phone's controls. Turn on the HeyPhone tunnel in WireGuard."]; });
  });
}
- (void)endRound { round++; gen++; due = NO; better = nil; [quiet invalidate]; quiet = nil; [task cancel]; task = nil; [self.request endAudio]; self.request = nil; partial = nil; }
- (void)silence:(id)t {
  NSString *s = partial; BOOL a = NO, b = NO; [self command:s woke:&a]; if (better) { [self command:better woke:&b]; if (b || !a) s = better; }  // Whisper's words, unless it lost the wake phrase
  [self endRound]; if ([s length]) [self heard:s]; if (!talking) [self beginRound]; }
- (void)beginRound {
  if (!on || talking) return;
  [self endRound]; int mine = round; long began = wrote; since = began;
  SFSpeechAudioBufferRecognitionRequest *r = [SFSpeechAudioBufferRecognitionRequest new];
  [r setShouldReportPartialResults:YES]; [r setRequiresOnDeviceRecognition:YES];  // speech never leaves the phone
  if (names) [r setContextualStrings:names];
  self.request = r;
  task = [speech recognitionTaskWithRequest:r resultHandler:^(SFSpeechRecognitionResult *res, NSError *err) {
    NSString *t = [[res bestTranscription] formattedString]; BOOL end = [res isFinal] || err;
    MAIN(^{
      if (mine != self->round) return;
      if ([t length] && !self->partial) { long lead = wrote - (long)(hz * 3); self->since = lead > began ? lead : began; }  // the first words were said just before this
      if ([t length] && ![t isEqualToString:self->partial]) { self->partial = t; [self hearing:t]; }
      if (end) dispatch_after(dispatch_time(0, 400000000), &_dispatch_main_q, ^{ if (mine == self->round) [self silence:nil]; });
    });
  }];
}
- (void)startAudio {
  NSError *e = nil; AVAudioSession *s = [AVAudioSession sharedInstance];
  [s setCategory:@"AVAudioSessionCategoryPlayAndRecord" mode:@"AVAudioSessionModeDefault" options:1 | 4 | 8 error:&e];  // mix, bluetooth, speaker
  [s setActive:YES error:&e]; [engine stop]; [[engine inputNode] removeTapOnBus:0];
  engine = [AVAudioEngine new]; AVAudioNode *in = [engine inputNode]; AVAudioFormat *f = [in outputFormatForBus:0];
  if ([f sampleRate] < 1) { on = NO; [self note:@"No microphone available. Another app may be using it, or screen mirroring is on."]; [self show]; return; }
  __weak HeyPhone *me = self;
  [in installTapOnBus:0 bufferSize:1024 format:f block:^(id b, id w) {
    const float *x = [(AVAudioPCMBuffer *)b floatChannelData][0]; unsigned n = [(AVAudioPCMBuffer *)b frameLength]; float top = 0;
    for (unsigned i = 0; x && i < n; i++) { float y = x[i] < 0 ? -x[i] : x[i]; if (y > top) top = y; }
    hz = [f sampleRate]; long at = wrote; for (unsigned i = 0; x && i < n; i++) ring[(at + i) % RING] = x[i]; wrote = at + n;
    loudness = top; [me.request appendAudioPCMBuffer:b]; }];
  [engine prepare]; e = nil;
  if (![engine startAndReturnError:&e]) { on = NO; [self note:[NSString stringWithFormat:@"Microphone: %@", [e localizedDescription]]]; [self show]; return; }
  on = YES; [self show]; [self beginRound];
}
- (void)audioChanged:(id)n { MAIN(^{ if (self->on) dispatch_after(dispatch_time(0, 700000000), &_dispatch_main_q, ^{ if (self->on) [self startAudio]; }); }); }
- (void)toggle {
  if (on) { on = NO; [self endRound]; [voice stopSpeakingAtBoundary:0]; [engine stop]; if (busy || awaiting) [self cancel]; [self show]; return; }
  [SFSpeechRecognizer requestAuthorization:^(long a) {
    [[AVAudioSession sharedInstance] requestRecordPermission:^(BOOL ok) {
      MAIN(^{ if (![self->speech supportsOnDeviceRecognition]) { [self note:@"This phone has no offline speech recognition for your language. Turn on Dictation in Settings, General, Keyboard, then try again."]; return; }
        if (a != 3 || !ok) { [self note:@"Allow Microphone and Speech Recognition for LiveContainer in Settings."]; return; } [self startAudio]; });
    }];
  }];
}
- (BOOL)application:(id)a didFinishLaunchingWithOptions:(id)o {
  app = self; Rect r = [[UIScreen mainScreen] bounds];
  NSString *p = [NSHomeDirectory() stringByAppendingPathComponent:@"Documents/token.txt"], *t = [NSString stringWithContentsOfFile:p encoding:UTF8 error:0];
  if ([t length] != 32) { unsigned char k[16]; arc4random_buf(k, 16); for (int i = 0; i < 16; i++) snprintf(token + 2 * i, 3, "%02x", k[i]); [[NSString stringWithUTF8String:token] writeToFile:p atomically:YES encoding:UTF8 error:0]; }
  else snprintf(token, 33, "%s", [t UTF8String]);
  NSString *keys = [NSString stringWithContentsOfFile:[NSHomeDirectory() stringByAppendingPathComponent:@"Documents/tunnel.txt"] encoding:UTF8 error:0];
  if ([keys length] >= 128) {  // our private key, then WireGuard's public key, in hex
    const char *h = [keys UTF8String]; unsigned char k[64]; for (int i = 0; i < 64; i++) { int v = 0; for (int j = 0; j < 2; j++) { char c = h[2 * i + j]; v = v * 16 + (c <= '9' ? c - '0' : c - 'a' + 10); } k[i] = v; }
    if (pc_tunnel_start(k, k + 32, 51820)) [self performSelectorOnMainThread:@selector(note:) withObject:@"Tunnel port 51820 is busy" waitUntilDone:NO];
  }
  id ink = [UIColor colorWithRed:.95 green:.96 blue:.98 alpha:1], bg = [UIColor colorWithRed:.04 green:.05 blue:.08 alpha:1], blue = [UIColor colorWithRed:.16 green:.42 blue:.95 alpha:1];
  window = [[UIWindow alloc] initWithFrame:r]; UIViewController *vc = [UIViewController new]; [window setRootViewController:vc]; UIView *v = [vc view]; [v setBackgroundColor:bg];
  status = [[UILabel alloc] initWithFrame:(Rect){24, 80, r.w - 48, 80}]; [status setNumberOfLines:2]; [status setTextAlignment:1]; [status setTextColor:ink]; [status setFont:[UIFont systemFontOfSize:26 weight:.3]]; [v addSubview:status];
  log = [[UITextView alloc] initWithFrame:(Rect){20, 180, r.w - 40, r.h - 390}]; [log setEditable:NO]; [log setBackgroundColor:bg]; [log setTextColor:ink]; [log setFont:[UIFont systemFontOfSize:17 weight:0]]; [log setText:@""]; [v addSubview:log];
  button = [UIButton buttonWithType:0]; [button setFrame:(Rect){40, r.h - 130, r.w - 80, 60}]; [button setBackgroundColor:blue]; [button setTitleColor:ink forState:0]; [[button titleLabel] setFont:[UIFont systemFontOfSize:20 weight:.3]]; [[button layer] setCornerRadius:18]; [button addTarget:self action:@selector(toggle) forControlEvents:1 << 6]; [v addSubview:button];
  voiceButton = [UIButton buttonWithType:0]; [voiceButton setFrame:(Rect){40, r.h - 195, r.w - 80, 50}]; [voiceButton setTitleColor:ink forState:0]; [[voiceButton titleLabel] setFont:[UIFont systemFontOfSize:18 weight:.2]]; [voiceButton addTarget:self action:@selector(voiceTapped) forControlEvents:1 << 6]; [v addSubview:voiceButton];
  [self hush:[[NSString stringWithContentsOfFile:[NSHomeDirectory() stringByAppendingPathComponent:@"Documents/voice.txt"] encoding:UTF8 error:0] isEqualToString:@"off"]];
  NSData *list = [NSData dataWithContentsOfFile:[NSHomeDirectory() stringByAppendingPathComponent:@"Documents/apps.json"]]; NSArray *all = list ? [[NSJSONSerialization JSONObjectWithData:list options:0 error:0] allKeys] : nil;
  NSMutableArray *hints = [NSMutableArray array]; [hints addObject:@"Jarvis"]; for (NSUInteger i = 0; i < [all count] && i < 95; i++) [hints addObject:[all objectAtIndex:i]]; names = hints;  // Apple's recogniser expects these words
  hearQ = dispatch_queue_create("hear", nil); [self loadWhisper];
  speech = [SFSpeechRecognizer new]; voice = [AVSpeechSynthesizer new]; [voice setDelegate:self];
  id c = [NSNotificationCenter defaultCenter]; [c addObserver:self selector:@selector(audioChanged:) name:@"AVAudioEngineConfigurationChangeNotification" object:nil]; [c addObserver:self selector:@selector(audioChanged:) name:@"AVAudioSessionInterruptionNotification" object:nil];
  brainQ = dispatch_queue_create("brain", nil); thoughtSem = dispatch_semaphore_create(0); answerSem = dispatch_semaphore_create(0);
  id home = NSHomeDirectory(); pc_host([[home stringByAppendingPathComponent:@"Documents"] UTF8String], [[home stringByAppendingPathComponent:@"tmp"] UTF8String], host);
  [self check:nil]; [NSTimer scheduledTimerWithTimeInterval:10 target:self selector:@selector(check:) userInfo:nil repeats:YES];
  void *th; pthread_create(&th, 0, server, 0); pthread_detach(th);
  [self show]; [window makeKeyAndVisible]; [self toggle]; return YES;
}
@end
int main(int n, char **v) { @autoreleasepool { return UIApplicationMain(n, v, nil, @"HeyPhone"); } }
