#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "quickjs.h"
#include "embedded-target.h"
extern char *render_json(const char*);
extern void render_free(char*);
static JSValue native(JSContext*c,JSValueConst self,int argc,JSValueConst*args){
const char*p=JS_ToCString(c,args[0]);if(!p)return JS_EXCEPTION;
char*ret=render_json(p);JS_FreeCString(c,p);
JSValue val=JS_ParseJSON(c,ret,strlen(ret),"renderer");render_free(ret);return val;
}
static JSValue out(JSContext *ctx,JSValueConst self,int argc,JSValueConst *argv) {
 for(int i=0;i<argc;i++){const char *s=JS_ToCString(ctx,argv[i]);if(s){fputs(s,stdout);JS_FreeCString(ctx,s);}}fputc('\n',stdout);return JS_UNDEFINED;
}
static JSRuntime* runtime;static JSContext* context;
int engine_run(void){
 JSRuntime*r=JS_NewRuntime();if(!r)return 2;
 JS_SetMemoryLimit(r,96*1024*1024);JS_SetMaxStackSize(r,1024*1024);
 JSContext*c=JS_NewContext(r);if(!c)return 2;
 JSValue global=JS_GetGlobalObject(c);
 JS_SetPropertyStr(c,global,"print",JS_NewCFunction(c,out,"print",1));
 JS_SetPropertyStr(c,global,"nativeCanvas",JS_NewCFunction(c,native,"nativeCanvas",1));JS_FreeValue(c,global);
 JSValue v=JS_Eval(c,(char*)embedded,embedded_len,"roadkill.js",JS_EVAL_TYPE_GLOBAL);
 int code=0;
 if(JS_IsException(v)){
  JSValue err=JS_GetException(c);const char*s=JS_ToCString(c,err);
  fprintf(stderr,"Roadkill JavaScript: %s\n",s?s:"unknown");JS_FreeCString(c,s);JS_FreeValue(c,err);code=1;
 }
 JS_FreeValue(c,v);runtime=r;context=c;return code;
}


int engine_tick(const char* events,double now){
 JSValue global=JS_GetGlobalObject(context);
 JSValue fn=JS_GetPropertyStr(context,global,"standaloneFrame");
 JSValue args[2]={JS_ParseJSON(context,events,strlen(events),"events"),JS_NewFloat64(context,now)};
 JSValue v=JS_Call(context,fn,global,2,args);
 int result=JS_IsException(v);
 if(result){JSValue e=JS_GetException(context);const char*s=JS_ToCString(context,e);fprintf(stderr,"frame: %s\n",s);JS_FreeCString(context,s);JS_FreeValue(context,e);}
 JS_FreeValue(context,v);JS_FreeValue(context,fn);JS_FreeValue(context,global);JS_FreeValue(context,args[0]);JS_FreeValue(context,args[1]);return result;
}

int engine_frames(void){JSValue g=JS_GetGlobalObject(context);JSValue v=JS_GetPropertyStr(context,g,"nativeRenderedFrames");int32_t n=0;JS_ToInt32(context,&n,v);JS_FreeValue(context,v);JS_FreeValue(context,g);return n;}
