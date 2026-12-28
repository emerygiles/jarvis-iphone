#include <cstdio>
#include <vector>
#include <chrono>
extern "C" int wh_load(const char*); extern "C" float wh_text(const float*,int,const char*,char*,int);
int main(int c,char**v){ wh_load(v[1]); for(int i=3;i<c;i++){ FILE*f=fopen(v[i],"rb"); std::vector<float> s(16000*30); int n=fread(s.data(),4,s.size(),f); fclose(f); char o[2000]; auto t=std::chrono::steady_clock::now(); float p=wh_text(s.data(),n,v[2],o,2000); printf("%s %.1fs audio, %.2fs, none=%.2f:%s\n",v[i],n/16000.,std::chrono::duration<double>(std::chrono::steady_clock::now()-t).count(),p,o);} }
