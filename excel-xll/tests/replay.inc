/* Included by harness.c: the gate builds that translation unit. */
#include <stdlib.h>
#include <inttypes.h>
struct Operands { XLOPER12 x, k, z; XLOPER12 *cells; double a, b, c, d; };
static XLOPER12 range(XLOPER12 *cells, size_t n) {
    XLOPER12 value = {.xltype = xltypeMulti}; value.val.array.rows = 1;
    value.val.array.columns = (int32_t)n; value.val.array.lparray = cells; return value;
}
struct Wire { size_t head, nx, nz, nk; };
static int take_index(const double *a, size_t na, size_t *head, size_t *value) {
    if (*head>=na) { return 0; }
    double number=a[(*head)++];
    if (!(number>=0 && number<=(double)na) || floor(number)!=number) { return 0; }
    *value=(size_t)number; return 1;
}
static int wire_header(const char *shape, const double *a, size_t na, struct Operands *o, struct Wire *w) {
    if (na<1) { return 0; }
    if (strcmp(shape,"CIRC2")==0) { if (na<3) { return 0; } o->a=a[0]; o->b=a[1]; w->head=2; }
    else if (strcmp(shape,"AXIS")==0) { if (na<5) { return 0; } o->b=a[2]; o->a=a[3]; w->head=4; }
    else if (strcmp(shape,"NSR")!=0 && strcmp(shape,"CIRC")!=0 && strcmp(shape,"FIR")!=0) { o->a=a[0]; w->head=1; }
    if (!take_index(a,na,&w->head,&w->nx)) { return 0; }
    if (strcmp(shape,"BATCH")==0 && !take_index(a,na,&w->head,&w->nz)) { return 0; }
    if (strcmp(shape,"NSR")==0 && !take_index(a,na,&w->head,&w->nk)) { return 0; }
    return w->nx<=na-w->head && w->nz<=na-w->head-w->nx && w->nk<=na-w->head-w->nx;
}
static int unpack_scalars(const double *a, size_t na, struct Operands *o) {
    if (na<1 || na>4) { return 0; }
    o->a=a[0]; if (na>1) { o->b=a[1]; } if (na>2) { o->c=a[2]; } if (na>3) { o->d=a[3]; } return 1;
}
static int unpack(const char *shape, const double *a, size_t na, struct Operands *o) {
    if (strncmp(shape,"LEN",3)==0 || strcmp(shape,"COST")==0 || strcmp(shape,"CHOOSE")==0) { return unpack_scalars(a,na,o); }
    struct Wire w={0}; if (!wire_header(shape,a,na,o,&w)) { return 0; }
    o->cells=calloc(na+3,sizeof *o->cells); if (o->cells==NULL) { return 0; }
    for (size_t i=0;i<na;++i) { o->cells[i].xltype=xltypeNum; o->cells[i].val.num=a[i]; }
    o->x=range(o->cells+w.head,w.nx); w.head+=w.nx;
    if (strcmp(shape,"AXIS")==0) {
        o->cells[na].xltype=xltypeNum; o->cells[na].val.num=a[0];
        o->cells[na+1].xltype=xltypeNum; o->cells[na+1].val.num=a[1]; o->z=range(o->cells+na,2);
    } else if (strcmp(shape,"BATCH")==0) { o->z=range(o->cells+w.head,w.nz); w.head+=w.nz; }
    if (strcmp(shape,"NSR")==0) { o->k=range(o->cells+w.head,w.nk); w.head+=w.nk; o->z=range(o->cells+w.head,na-w.head); }
    else { o->k=range(o->cells+w.head,na-w.head); }
    return 1; }
static XLOPER12 *invoke_LEN1(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(double a); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(o->a); }
static XLOPER12 *invoke_COST(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(o->a, o->b, o->c, o->d); }
static XLOPER12 *invoke_CHOOSE(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(o->a, o->b, o->c, o->d); }
static XLOPER12 *invoke_CIRC(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, &o->k); }
static XLOPER12 *invoke_CIRC2(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, double a, XLOPER12 *k, double b); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, o->a, &o->k, o->b); }
static XLOPER12 *invoke_DIRECT(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, &o->k, o->a); }
static XLOPER12 *invoke_FFT(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, &o->k, o->a); }
static XLOPER12 *invoke_BATCH(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *z, XLOPER12 *k, double a); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, &o->z, &o->k, o->a); }
static XLOPER12 *invoke_AXIS(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *z, double b, XLOPER12 *k, double a); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, &o->z, o->b, &o->k, o->a); }
static XLOPER12 *invoke_STREAM(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, &o->k, o->a); }
static XLOPER12 *invoke_FIR(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, &o->k); }
static XLOPER12 *invoke_WIENER(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, &o->k, o->a); }
static XLOPER12 *invoke_NSR(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, XLOPER12 *z); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, &o->k, &o->z); }
static XLOPER12 *invoke_GCV(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, &o->k, o->a); }
static XLOPER12 *invoke_RL(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *x, XLOPER12 *k, double a); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(&o->x, &o->k, o->a); }
static XLOPER12 *invoke_LEN2(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(double a,double b); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(o->a, o->b); }
static XLOPER12 *invoke_LEN3(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(double a,double b,double c); Call call=NULL; memcpy((void *)&call,(const void *)&address,sizeof call); return call(o->a, o->b, o->c); }
static XLOPER12 *invoke_EXT_CONVOLVE_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, &o->z, &o->z, o->a); }
static XLOPER12 *invoke_EXT_CORRELATE_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, &o->z, &o->z, o->a); }
static XLOPER12 *invoke_EXT_FFTCONVOLVE_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, &o->z, &o->z, o->a); }
static XLOPER12 *invoke_EXT_FFTCORRELATE_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, &o->z, &o->z, o->a); }
static XLOPER12 *invoke_EXT_OACONVOLVE_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, &o->z, &o->z, o->a); }
static XLOPER12 *invoke_EXT_OACORRELATE_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, &o->z, &o->z, o->a); }
static XLOPER12 *invoke_EXT_CIRCULAR_CONVOLVE_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, &o->z, &o->z); }
static XLOPER12 *invoke_EXT_CIRCULAR_CORRELATE_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, &o->z, &o->z); }
static XLOPER12 *invoke_EXT_WIENER_DECONVOLVE_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, o->a, &o->z); }
static XLOPER12 *invoke_EXT_WIENER_DECONVOLVE_NSR_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, &o->z, &o->z); }
static XLOPER12 *invoke_EXT_TIKHONOV_LCURVE_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, &o->z); }
static XLOPER12 *invoke_EXT_TIKHONOV_LCURVE(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k); }
static XLOPER12 *invoke_EXT_TIKHONOV_GCV_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, double, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k, o->a, &o->z); }
static XLOPER12 *invoke_EXT_OUTPUT_LEN_3D(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->z, &o->z, o->a); }
static XLOPER12 *invoke_EXT_U3_WORK_LEN(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->z, &o->z, o->a); }
static XLOPER12 *invoke_EXT_CIRCULAR_CONVOLVE_3D(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->z, &o->k, &o->z); }
static XLOPER12 *invoke_EXT_CONVOLVE_3D(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->z, &o->k, &o->z, o->a); }
static XLOPER12 *invoke_EXT_CONVOLVE_3D_U(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->z, &o->k, &o->z, &o->z, &o->z, o->a); }
static XLOPER12 *invoke_EXT_CONVOLVE_EXACT(FARPROC address, struct Operands *o) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *, XLOPER12 *); Call call = NULL; memcpy((void *)&call, (const void *)&address, sizeof call); return call(&o->x, &o->k); }
static XLOPER12 *invoke_RS_UPFIRDN_LEN(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_UPFIRDN(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_UPFIRDN_U(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_RESAMPLE_POLY_LEN(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_KAISER_FILTER_LEN(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_KAISER_LOWPASS(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_RESAMPLE_POLY(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_RESAMPLE_POLY_U(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_RESAMPLE_POLY_KAISER(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_RESAMPLE_FOURIER(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_RESAMPLE_FOURIER_U(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_SAVGOL_COEFFS_WORK_LEN(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_SAVGOL_FILTER_WORK_LEN(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_SAVGOL_COEFFS(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_SAVGOL_FILTER(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_SAVGOL_FILTER_U(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_GAUSSIAN_KERNEL_LEN(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_GAUSSIAN_KERNEL(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_GAUSSIAN_FILTER_1D(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_GAUSSIAN_FILTER_1D_U(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_GAUSSIAN_FILTER_2D(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_RS_GAUSSIAN_FILTER_3D(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_LEN(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_TWO_RANGES(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_POLY(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_ASLS(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_BLANK(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_BLANK_U(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_FIND(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_AREA(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_AREA_U(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_RES(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_RES_U(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_NOISE(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_SNR(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke_PK_SNR_U(FARPROC address, struct Operands *o) { (void)address; (void)o; return NULL; }
static XLOPER12 *invoke(HMODULE module, const char *name, struct Operands *o) {
    static const struct { const char *name; XLOPER12 *(*call)(FARPROC,struct Operands *); } calls[]={
#define UDF(fn,id,shape,help) {#fn,invoke_##shape},
#include "udf_list.h"
#undef UDF
    };
    char procedure[128]; (void)snprintf(procedure,sizeof procedure,"xll_%s",name);
    FARPROC address=GetProcAddress(module,procedure); if (address==NULL) { return NULL; }
    for (size_t i=0;i<sizeof calls/sizeof calls[0];++i) { if (strcmp(name,calls[i].name)==0) { return calls[i].call(address,o); } }
    return NULL; }
static int same_bits(double a, double b) {
    uint64_t x=0; uint64_t y=0; memcpy(&x,&a,sizeof x); memcpy(&y,&b,sizeof y); return x==y; }
static int equal_result(const XLOPER12 *got, const double *want, size_t n, int32_t status) {
    if (got==NULL) { return 0; }
    if (status!=0) {
        int32_t kind=rm_conv_error_kind(status);
        return got->xltype==xltypeErr && got->val.err==(kind==RM_CONV_INVALID_INPUT || kind==RM_CONV_NO_VALUE ? xlerrNum : xlerrValue);
    }
    if (got->xltype==xltypeNum) { return n==1 && same_bits(got->val.num,*want); }
    if (got->xltype!=xltypeMulti || got->val.array.rows!=1 || got->val.array.columns<0 || (size_t)got->val.array.columns!=n) { return 0; }
    for (size_t i=0;i<n;++i) {
        if (got->val.array.lparray[i].xltype!=xltypeNum || !same_bits(got->val.array.lparray[i].val.num,want[i])) { return 0; }
    }
    return 1; }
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
    return 1; }
static const char *shape_of(const char *name) {
    static const struct { const char *name; const char *shape; } shapes[]={
#define UDF(fn,id,shape,help) {#fn,#shape},
#include "udf_list.h"
#undef UDF
    };
    for (size_t i=0;i<sizeof shapes/sizeof shapes[0];++i) { if (strcmp(name,shapes[i].name)==0) { return shapes[i].shape; } }
    return NULL; }
static int replay_line(HMODULE module, char **f) {
    double *args=NULL; double *want=NULL; size_t na=0; size_t nw=0; struct Operands o={0};
    int ok=hex_list(f[4],&args,&na) && hex_list(f[5],&want,&nw);
    if (ok) { ok=unpack(shape_of(f[2]),args,na,&o); }
    if (ok) { ok=equal_result(invoke(module,f[2],&o),want,nw,(int32_t)strtol(f[6],NULL,10)); }
    free(o.cells); free(args); free(want); return ok;
}
static int fields(char *line, char **f) {
    char *context=NULL; size_t n=0;
    for (char *part=strtok_s(line,"\t\r\n",&context);part!=NULL && n<9;part=strtok_s(NULL,"\t\r\n",&context)) { f[n++]=part; }
    return n==8 && strcmp(f[0],"R")==0; }
static int replay(HMODULE module, const char *path) {
    FILE *file=path==NULL ? NULL : fopen(path,"r");
    if (file==NULL) { (void)fprintf(stderr,"XLL: missing results file\n"); return 1; }
    char *line=malloc(1048576); if (line==NULL) { (void)fclose(file); return 1; }
    size_t rows=0; size_t replayed=0; size_t skipped=0; size_t diffs=0; size_t end=SIZE_MAX;
    while (fgets(line,1048576,file)!=NULL) {
        if (strncmp(line,"END ",4)==0 || strncmp(line,"END\t",4)==0) { end=(size_t)strtoull(line+4,NULL,10); continue; }
        char *f[9]={0};
        if (!fields(line,f)) { ++diffs; continue; }
        ++rows;
        if (strcmp(f[1],"f64")!=0 || shape_of(f[2])==NULL) { ++skipped; continue; }
        ++replayed;
        if (!replay_line(module,f)) { if (diffs<10) { (void)fprintf(stderr,"XLL replay: %s %s differs\n",f[2],f[3]); } ++diffs; }
    }
    if (ferror(file)!=0 || rows!=end || replayed==0) { ++diffs; }
    free(line); (void)fclose(file);
    (void)printf("XLL replay: %llu rows, %llu replayed, %llu skipped (f32 or unregistered), %llu differences\n",(unsigned long long)rows,(unsigned long long)replayed,(unsigned long long)skipped,(unsigned long long)diffs);
    return diffs==0 ? 0 : 1; }
