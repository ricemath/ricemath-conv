      >>SOURCE FORMAT FREE
*> Replay of tests/data/baseline.tsv and tests/data/peaks.tsv, read in place by prepare.sh. Each
*> row calls the C function through the paragraph of RMCONV-CALLS.cpy and compares each output
*> with the reference value at the tolerance of tests/baseline.rs and tests/peaks.rs: 1e-12
*> of (1 + |value|), and 1e-8 for baseline_asls. Then one invalid input for each function.
*> Replay line: name a b c d nx ny ne x... y... expected...   (nan is written as nan)
identification division.
program-id. replay-peaks.
environment division.
configuration section.
repository. function all intrinsic.
input-output section.
file-control.
    select replay assign to ws-path organization is line sequential.
data division.
file section.
fd replay.
01 rec pic x(12000).
working-storage section.
copy "RMCONV-ARGS.cpy".
copy "RMCONV-DETAIL.cpy".
01 ws-path pic x(256).
01 ws-eof pic 9 value 0.
01 tok pic x(64).
01 ptr pic 9(5).
01 fn pic x(28).
01 nan-bits usage binary-double unsigned value 9221120237041090560.
01 nan-d redefines nan-bits usage comp-2.
01 par.
   05 pv usage comp-2 occurs 4.
01 nxr usage binary-double unsigned.
01 nyr usage binary-double unsigned.
01 ner usage binary-double unsigned.
01 xs.
   05 xv usage comp-2 occurs 130.
01 ys.
   05 yv usage comp-2 occurs 130.
01 es.
   05 ev usage comp-2 occurs 130.
01 bs.
   05 bv usage comp-2 occurs 130.
01 cs.
   05 cv usage comp-2 occurs 130.
01 sds.
   05 sv usage comp-2 occurs 130.
01 wk.
   05 wv usage comp-2 occurs 800.
01 wz.
   05 wzv usage binary-double unsigned occurs 300.
01 lim.
   05 lv usage comp-2 occurs 5.
01 lr.
   05 lrv usage comp-2 occurs 4.
01 peaks-area.
   05 pk occurs 8.
      10 pk-index usage binary-double unsigned.
      10 pk-position usage comp-2.
      10 pk-height usage comp-2.
      10 pk-fit-height usage comp-2.
      10 pk-prominence usage comp-2.
      10 pk-left-base usage binary-double unsigned.
      10 pk-right-base usage binary-double unsigned.
      10 pk-width usage comp-2.
      10 pk-left-x usage comp-2.
      10 pk-right-x usage comp-2.
01 pk-fields redefines peaks-area.
   05 pf occurs 8.
      10 pfv usage comp-2 occurs 10.
01 sp-pair.
   05 spv usage comp-2 occurs 2.
01 sw-pair.
   05 swv usage comp-2 occurs 2.
01 val-d usage comp-2.
01 std-d usage comp-2.
01 std-one usage comp-2.
01 std-two usage comp-2.
01 written usage binary-double unsigned.
01 outlen usage binary-double unsigned.
01 i pic 9(5).
01 j pic 9(5).
01 tol usage comp-2.
01 diff usage comp-2.
01 got usage comp-2.
01 bad pic 9.
01 checks pic 9(9) value 0.
01 fails pic 9(9) value 0.
procedure division.
main.
    accept ws-path from command-line
    open input replay
    perform until ws-eof = 1
        read replay
            at end move 1 to ws-eof
            not at end perform one-row
        end-read
    end-perform
    close replay
    perform invalid-inputs
    display "replay-peaks: " checks " checks, " fails " failed"
    if fails > 0 or checks = 0
        display "replay-peaks FAILED"
        stop run returning 1
    end-if
    display "replay-peaks OK"
    stop run returning 0.
next-token.
    move spaces to tok
    unstring rec delimited by all space into tok with pointer ptr.
read-number.
    perform next-token
    if tok(1:3) = "nan"
        move nan-d to val-d
    else
        compute val-d = function numval-f(tok)
    end-if.
one-row.
    add 1 to checks
    move 1 to ptr
    perform next-token
    move tok to fn
    perform next-token
    perform varying i from 1 by 1 until i > 4
        perform read-number
        move val-d to pv(i)
    end-perform
    perform next-token
    compute nxr = function numval(tok)
    perform next-token
    compute nyr = function numval(tok)
    perform next-token
    compute ner = function numval(tok)
    perform varying i from 1 by 1 until i > nxr
        perform read-number
        move val-d to xv(i)
    end-perform
    perform varying i from 1 by 1 until i > nyr
        perform read-number
        move val-d to yv(i)
    end-perform
    perform varying i from 1 by 1 until i > ner
        perform read-number
        move val-d to ev(i)
    end-perform
    perform varying i from 1 by 1 until i > 130
        move 0 to bv(i) cv(i) sv(i)
    end-perform
    move 0 to bad written
    move 0.000000000001 to tol
    perform call-it
    if bad = 1
        add 1 to fails
        display "FAIL " fn " rc " RM-STATUS " written " written
    end-if.
point-all.
    set RM-x to address of xs
    set RM-y to address of ys
    set RM-detail to address of RM-CONV-DETAIL
    set RM-written to address of written
    set RM-baseline to address of bs
    set RM-corrected to address of cs
    set RM-out-std to address of sds
    set RM-work to address of wk
    set RM-value to address of val-d
    move nxr to RM-nx
    move nyr to RM-ny
    move nyr to RM-nbaseline RM-ncorrected RM-nout-std.
check-status.
    if RM-STATUS not = 0
        move 1 to bad
    end-if.
check-one.
    compute diff = function abs(got - ev(j))
    if diff > tol * (1 + function abs(ev(j)))
        move 1 to bad
    end-if.
call-it.
    perform point-all
    evaluate fn
    when "baseline_two_ranges"
        set RM-left to address of lr
        set RM-right to address of cs
        perform two-ranges
    when "baseline_asls_work_len"
        compute RM-n = pv(1)
        set RM-out to address of written
        perform rm-conv-baseline-asls-work-len
        perform check-status
        compute got = written
        move 2 to j
        perform check-one
    when "baseline_asls"
        perform asls
    when "baseline_blank"
        perform blank
    when "baseline_blank_u"
        perform blank-u
    when "find_peaks_work_len"
        compute RM-n = pv(1)
        set RM-out to address of written
        perform rm-conv-find-peaks-work-len
        perform check-status
        compute got = written
        move 1 to j
        perform check-one
    when "find_peaks"
        perform peaks
    when "peak_area"
    when "peak_area_baseline"
        perform area
    when "peak_area_u"
    when "peak_area_baseline_u"
        perform area-u
    when "peak_resolution"
    when "peak_resolution_u"
        perform resolution
    when "noise_std"
        perform noise
    when "peak_snr"
    when "peak_snr_u"
        perform snr
    when other
        move 1 to bad
    end-evaluate.
two-ranges.
    move pv(1) to lrv(1)
    move pv(2) to lrv(2)
    move pv(3) to xv(131 - 130 + 129)
    perform two-ranges-call.
two-ranges-call.
    continue.
