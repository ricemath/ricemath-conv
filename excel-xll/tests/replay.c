/* Included by harness.c: the gate builds that translation unit. */
#include <stdlib.h>
#include <inttypes.h>
struct Operands { XLOPER12 x, k, z; XLOPER12 *cells; double a, b, c, d; };
static XLOPER12 range(XLOPER12 *cells, size_t n) {
    XLOPER12 value = {.xltype = xltypeMulti}; value.val.array.rows = 1;
    value.val.array.columns = (int32_t)n; value.val.array.lparray = cells; return value;
}
static int unpack(const char *shape, double *a, size_t na, struct Operands *o) {
    size_t head = 0; size_t nx = 0; size_t nz = 0; size_t nk = 0;
    if (strcmp(shape,"LEN1") == 0 || strcmp(shape,"LEN2") == 0 || strcmp(shape,"LEN3") == 0 || strcmp(shape,"COST") == 0 || strcmp(shape,"CHOOSE") == 0) {
        if (na < 1 || na > 4) { return 0; }
        o->a=a[0]; o->b=na>1?a[1]:0; o->c=na>2?a[2]:0; o->d=na>3?a[3]:0; return 1;
    }
    if (na == 0) { return 0; }
    if (strcmp(shape,"CIRC2") == 0) { if (na<3) { return 0; } o->a=a[0]; o->b=a[1]; head=2; }
    else if (strcmp(shape,"AXIS") == 0) { if (na<5) { return 0; } o->b=a[2]; o->a=a[3]; head=4; nz=2; }
    else if (strcmp(shape,"NSR") != 0 && strcmp(shape,"CIRC") != 0 && strcmp(shape,"FIR") != 0) { if (na<2) { return 0; } o->a=a[0]; head=1; }
    if (!(a[head]>=0 && a[head] <= (double)na) || floor(a[head])!=a[head]) { return 0; }
    nx=(size_t)a[head++];
    if (strcmp(shape,"BATCH") == 0 || strcmp(shape,"NSR") == 0) {
        if (head>=na || !(a[head]>=0 && a[head]<=(double)na) || floor(a[head])!=a[head]) { return 0; }
        if (strcmp(shape,"NSR") == 0) { nk=(size_t)a[head++]; } else { nz=(size_t)a[head++]; }
    }
    if (nx>na-head || (strcmp(shape,"AXIS")!=0 && nz>na-head-nx) || nk>na-head-nx) { return 0; }
    o->cells=calloc(na+3,sizeof *o->cells); if (o->cells==NULL) { return 0; }
    for (size_t i=0;i<na;++i) { o->cells[i].xltype=xltypeNum; o->cells[i].val.num=a[i]; }
    o->x=range(o->cells+head,nx); head+=nx;
    if (strcmp(shape,"AXIS") == 0) {
        o->cells[na].xltype=xltypeNum; o->cells[na].val.num=a[0];
        o->cells[na+1].xltype=xltypeNum; o->cells[na+1].val.num=a[1]; o->z=range(o->cells+na,2);
    } else if (strcmp(shape,"BATCH") == 0) { o->z=range(o->cells+head,nz); head+=nz; }
    if (strcmp(shape,"NSR") == 0) { o->k=range(o->cells+head,nk); head+=nk; o->z=range(o->cells+head,na-head); }
    else { o->k=range(o->cells+head,na-head); }
    return 1;
}
#define INVOKE_LEN1 call(o->a)
#define INVOKE_COST call(o->a, o->b, o->c, o->d)
#define INVOKE_CHOOSE call(o->a, o->b, o->c, o->d)
#define INVOKE_CIRC call(&o->x, &o->k)
#define INVOKE_CIRC2 call(&o->x, o->a, &o->k, o->b)
#define INVOKE_DIRECT call(&o->x, &o->k, o->a)
#define INVOKE_FFT call(&o->x, &o->k, o->a)
#define INVOKE_BATCH call(&o->x, &o->z, &o->k, o->a)
#define INVOKE_AXIS call(&o->x, &o->z, o->b, &o->k, o->a)
#define INVOKE_STREAM call(&o->x, &o->k, o->a)
#define INVOKE_FIR call(&o->x, &o->k)
#define INVOKE_WIENER call(&o->x, &o->k, o->a)
#define INVOKE_NSR call(&o->x, &o->k, &o->z)
#define INVOKE_GCV call(&o->x, &o->k, o->a)
#define INVOKE_RL call(&o->x, &o->k, o->a)
#define INVOKE_LEN2 call(o->a, o->b)
#define INVOKE_LEN3 call(o->a, o->b, o->c)
static XLOPER12 *invoke(HMODULE module, const char *name, struct Operands *o) {
    char procedure[128]; (void)snprintf(procedure,sizeof procedure,"xll_%s",name);
    FARPROC address=GetProcAddress(module,procedure);
    if (address==NULL) { return NULL; }
#define CALL_LEN1(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(double a); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_LEN1; }
#define CALL_COST(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_COST; }
#define CALL_CHOOSE(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_CHOOSE; }
#define CALL_CIRC(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_CIRC; }
#define CALL_CIRC2(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, double a, XLOPER12 *k, double b); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_CIRC2; }
#define CALL_DIRECT(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_DIRECT; }
#define CALL_FFT(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_FFT; }
#define CALL_BATCH(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *z, XLOPER12 *k, double a); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_BATCH; }
#define CALL_AXIS(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *z, double b, XLOPER12 *k, double a); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_AXIS; }
#define CALL_STREAM(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_STREAM; }
#define CALL_FIR(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_FIR; }
#define CALL_WIENER(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_WIENER; }
#define CALL_NSR(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, XLOPER12 *z); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_NSR; }
#define CALL_GCV(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_GCV; }
#define CALL_RL(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_RL; }
#define CALL_LEN2(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(double a, double b); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_LEN2; }
#define CALL_LEN3(fn) if (strcmp(name,#fn)==0) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c); Call call=NULL; memcpy(&call,&address,sizeof call); return INVOKE_LEN3; }
#define UDF(fn,id,shape,help) CALL_##shape(fn)
#include "udf_list.h"
#undef UDF
    return NULL;
}
static int equal_result(const XLOPER12 *got, const double *want, size_t n, int32_t status) {
    if (got==NULL) { return 0; }
    if (status!=0) {
        int32_t kind=rm_conv_error_kind(status);
        return got->xltype==xltypeErr && got->val.err==(kind==RM_CONV_INVALID_INPUT || kind==RM_CONV_NO_VALUE ? xlerrNum : xlerrValue);
    }
    if (got->xltype==xltypeNum) { return n==1 && memcmp(&got->val.num,want,sizeof *want)==0; }
    if (got->xltype!=xltypeMulti || got->val.array.rows!=1 || got->val.array.columns<0 || (size_t)got->val.array.columns!=n) { return 0; }
    for (size_t i=0;i<n;++i) {
        if (got->val.array.lparray[i].xltype!=xltypeNum || memcmp(&got->val.array.lparray[i].val.num,want+i,sizeof *want)!=0) { return 0; }
    }
    return 1;
}
static int hex_list(char *text, double **out, size_t *n) {
    *n=0; if (strcmp(text,"-")==0) { return 1; }
    size_t capacity=strlen(text)/16+1; *out=calloc(capacity,sizeof **out);
    if (*out==NULL) { return 0; }
    char *context=NULL;
    for (const char *item=strtok_s(text,",",&context);item!=NULL;item=strtok_s(NULL,",",&context)) {
        char *end=NULL; uint64_t bits=strtoull(item,&end,16);
        if (strlen(item)!=16 || end==NULL || *end!='\0' || *n>=capacity) { return 0; }
        memcpy(*out+(*n)++,&bits,sizeof bits);
    }
    return 1;
}
static const char *shape_of(const char *name) {
#define UDF(fn,id,shape,help) if (strcmp(name,#fn)==0) { return #shape; }
#include "udf_list.h"
#undef UDF
    return NULL;
}
static int replay_line(HMODULE module, char **f) {
    double *args=NULL; double *want=NULL; size_t na=0; size_t nw=0; struct Operands o={0};
    int ok=hex_list(f[4],&args,&na) && hex_list(f[5],&want,&nw);
    if (ok) { ok=unpack(shape_of(f[2]),args,na,&o); }
    if (ok) { ok=equal_result(invoke(module,f[2],&o),want,nw,(int32_t)strtol(f[6],NULL,10)); }
    free(o.cells); free(args); free(want); return ok;
}
static int replay(HMODULE module, const char *path) {
    FILE *file=path==NULL ? NULL : fopen(path,"r");
    if (file==NULL) { (void)fprintf(stderr,"XLL: missing results file\n"); return 1; }
    char *line=malloc(1048576); if (line==NULL) { (void)fclose(file); return 1; }
    size_t rows=0; size_t replayed=0; size_t skipped=0; size_t diffs=0; size_t end=SIZE_MAX;
    while (fgets(line,1048576,file)!=NULL) {
        if (strncmp(line,"END ",4)==0 || strncmp(line,"END\t",4)==0) { end=(size_t)strtoull(line+4,NULL,10); continue; }
        char *f[9]={0}; char *context=NULL; size_t nf=0;
        for (char *part=strtok_s(line,"\t\r\n",&context);part!=NULL && nf<9;part=strtok_s(NULL,"\t\r\n",&context)) { f[nf++]=part; }
        if (nf!=8 || strcmp(f[0],"R")!=0) { ++diffs; continue; }
        ++rows;
        if (strcmp(f[1],"f64")!=0 || shape_of(f[2])==NULL) { ++skipped; continue; }
        ++replayed;
        if (!replay_line(module,f)) { if (diffs<10) { (void)fprintf(stderr,"XLL replay: %s %s differs\n",f[2],f[3]); } ++diffs; }
    }
    if (ferror(file)!=0 || rows!=end || replayed==0) { ++diffs; }
    free(line); (void)fclose(file);
    (void)printf("XLL replay: %llu rows, %llu replayed, %llu skipped (f32 or unregistered), %llu differences\n",(unsigned long long)rows,(unsigned long long)replayed,(unsigned long long)skipped,(unsigned long long)diffs);
    return diffs==0 ? 0 : 1;
}
