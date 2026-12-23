       >>SOURCE FORMAT FREE
identification division.
program-id. check-uncertainty.
environment division.
configuration section.
repository. function all intrinsic.
data division.
working-storage section.
copy "RMCONV-ARGS.cpy".
copy "RMCONV-DETAIL.cpy".
01 x. 02 xv usage float-long occurs 3.
01 k. 02 kv usage float-long occurs 2.
01 sx usage float-long value 0.125.
01 sk usage float-long value 0.
01 out-buffer. 02 ov usage float-long occurs 4.
01 std-buffer. 02 sv usage float-long occurs 4.
01 work-buffer. 02 wv usage float-long occurs 128.
01 scratch-buffer. 02 scv usage float-long occurs 128.
01 written usage binary-double unsigned.
procedure division.
main.
    move 1 to xv(1) kv(1)
    move 2 to xv(2) kv(2)
    move 3 to xv(3)
    set RM-x to address of x
    set RM-k to address of k
    set RM-std-dev to address of sx
    set RM-std-dev-k to address of sk
    set RM-out to address of out-buffer
    set RM-out-std to address of std-buffer
    set RM-work to address of work-buffer
    set RM-scratch to address of scratch-buffer
    set RM-detail to address of RM-CONV-DETAIL
    move 3 to RM-nx
    move 2 to RM-nk
    move 1 to RM-nstd-dev RM-nstd-dev-k
    move 4 to RM-nout RM-nout-std
    move 128 to RM-nwork
    move 64 to RM-nscratch
    move 0 to RM-mode
    set RM-written to address of written
    perform rm-conv-convolve-u
    if RM-STATUS not = 0 display "convolve failed" stop run returning 1 end-if
    if function abs(sv(2) ** 2 - 0.078125) > 0.000000000001
        display "variance mismatch" stop run returning 1 end-if
    perform rm-conv-correlate-u
    if RM-STATUS not = 0 display "correlate failed" stop run returning 1 end-if
    if function abs(sv(2) ** 2 - 0.078125) > 0.000000000001
        display "variance mismatch" stop run returning 1 end-if
    perform rm-conv-fftconvolve-u
    if RM-STATUS not = 0 display "fftconvolve failed" stop run returning 1 end-if
    if function abs(sv(2) ** 2 - 0.078125) > 0.000000000001
        display "variance mismatch" stop run returning 1 end-if
    perform rm-conv-fftcorrelate-u
    if RM-STATUS not = 0 display "fftcorrelate failed" stop run returning 1 end-if
    if function abs(sv(2) ** 2 - 0.078125) > 0.000000000001
        display "variance mismatch" stop run returning 1 end-if
    perform rm-conv-oaconvolve-u
    if RM-STATUS not = 0 display "oaconvolve failed" stop run returning 1 end-if
    if function abs(sv(2) ** 2 - 0.078125) > 0.000000000001
        display "variance mismatch" stop run returning 1 end-if
    perform rm-conv-oacorrelate-u
    if RM-STATUS not = 0 display "oacorrelate failed" stop run returning 1 end-if
    if function abs(sv(2) ** 2 - 0.078125) > 0.000000000001
        display "variance mismatch" stop run returning 1 end-if
    display ov(1) " +/- " sv(1)
    move -1 to sx
    perform rm-conv-convolve-u
    if RM-STATUS = 0 or RM-DETAIL-FIELD(1:7) not = "std_dev"
        display "std_dev error missing" stop run returning 1 end-if
    display "COBOL uncertainty: all passed"
    stop run returning 0.
copy "RMCONV-CALLS.cpy".
