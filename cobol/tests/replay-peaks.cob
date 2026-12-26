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
   05 lrv usage comp-2 occurs 2.
01 rr.
   05 rrv usage comp-2 occurs 2.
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
        display "FAIL " fn " rc " RM-STATUS " written " written " " function trim(RM-DETAIL-FIELD) ": " function trim(RM-DETAIL-REASON)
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
    move 800 to RM-nwork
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
        perform two-ranges
    when "baseline_asls_work_len"
        compute RM-n = pv(1)
        set RM-out to address of written
        perform rm-conv-baseline-asls-work-len
        perform check-status
        compute got = written
        move 1 to j
        perform check-one
    when "baseline_asls"
        perform do-asls
    when "baseline_polynomial"
        perform do-polynomial
    when "baseline_blank"
    when "baseline_blank_u"
        perform do-blank
    when "find_peaks_work_len"
        compute RM-n = pv(1)
        set RM-out to address of written
        perform rm-conv-find-peaks-work-len
        perform check-status
        compute got = written
        move 1 to j
        perform check-one
    when "find_peaks"
        perform do-peaks
    when "peak_area"
    when "peak_area_baseline"
    when "peak_area_u"
    when "peak_area_baseline_u"
        perform do-area
    when "peak_resolution"
    when "peak_resolution_u"
        perform do-resolution
    when "noise_std"
        perform do-noise
    when "peak_snr"
    when "peak_snr_u"
        perform do-snr
    when other
        move 1 to bad
    end-evaluate.
two-ranges.
    move pv(1) to lrv(1)
    move pv(2) to lrv(2)
    move pv(3) to rrv(1)
    move pv(4) to rrv(2)
    set RM-left to address of lr
    set RM-right to address of rr
    perform rm-conv-baseline-two-ranges
    perform check-status
    perform varying j from 1 by 1 until j > nxr
        move bv(j) to got
        perform check-one
    end-perform.
do-asls.
    *> x is empty in the asls rows: the curve is the y list; the work length is 6 n.
    set RM-y to address of ys
    move nyr to RM-n
    set RM-out to address of outlen
    perform rm-conv-baseline-asls-work-len
    perform check-status
    move outlen to RM-nwork
    move pv(1) to RM-lambda
    move pv(2) to RM-p
    compute RM-max-iter = pv(3)
    move pv(4) to RM-tol
    move 0.00000001 to tol
    perform rm-conv-baseline-asls
    perform check-status
    perform varying j from 1 by 1 until j > nyr
        move bv(j) to got
        perform check-one
    end-perform.
do-polynomial.
    *> degree is a, rounds of clipping is b; the x list is the axis and y the curve.
    compute RM-degree = pv(1)
    compute RM-clips = pv(2)
    move 0.00000001 to tol
    perform rm-conv-baseline-polynomial
    perform check-status
    perform varying j from 1 by 1 until j > nyr
        move bv(j) to got
        perform check-one
    end-perform.
do-blank.
    *> The blank is the x list; baseline_blank compares the corrected values and
    *> baseline_blank_u compares the standard uncertainties.
    set RM-blank to address of xs
    move nxr to RM-nblank
    move pv(1) to RM-scale
    move pv(2) to std-one
    move pv(3) to std-two
    set RM-std-y to address of std-one
    set RM-std-blank to address of std-two
    move 1 to RM-nstd-y RM-nstd-blank
    if fn = "baseline_blank"
        perform rm-conv-baseline-blank
        perform check-status
        perform varying j from 1 by 1 until j > nyr
            move cv(j) to got
            perform check-one
        end-perform
    else
        perform rm-conv-baseline-blank-u
        perform check-status
        perform varying j from 1 by 1 until j > nyr
            move sv(j) to got
            perform check-one
        end-perform
    end-if.
do-peaks.
    perform varying i from 1 by 1 until i > 5
        move nan-d to lv(i)
    end-perform
    *> limits: min_height, min_prominence, min_distance, min_width, width_fraction
    move pv(4) to lv(1)
    move pv(2) to lv(2)
    move pv(3) to lv(3)
    move pv(1) to lv(5)
    set RM-limits to address of lim
    set RM-peaks to address of peaks-area
    set RM-work to address of wz
    move 8 to RM-npeaks
    move 300 to RM-nwork
    perform rm-conv-find-peaks
    perform check-status
    if written * 10 not = ner
        move 1 to bad
    end-if
    if bad = 0
        perform varying i from 1 by 1 until i > written
            perform check-peak
        end-perform
    end-if.
check-peak.
    *> Order of the reference values of a peak: index, position, height, fit_height, prominence,
    *> left_base, right_base, width, left_x, right_x.
    compute j = (i - 1) * 10 + 1
    compute got = pk-index(i)
    perform check-one
    add 1 to j
    move pk-position(i) to got
    perform check-one
    add 1 to j
    move pk-height(i) to got
    perform check-one
    add 1 to j
    move pk-fit-height(i) to got
    perform check-one
    add 1 to j
    move pk-prominence(i) to got
    perform check-one
    add 1 to j
    compute got = pk-left-base(i)
    perform check-one
    add 1 to j
    compute got = pk-right-base(i)
    perform check-one
    add 1 to j
    move pk-width(i) to got
    perform check-one
    add 1 to j
    move pk-left-x(i) to got
    perform check-one
    add 1 to j
    move pk-right-x(i) to got
    perform check-one.
do-area.
    move pv(1) to RM-lo
    move pv(2) to RM-hi
    set RM-std-y to address of std-one
    move pv(3) to std-one
    move 1 to RM-nstd-y
    set RM-out-std to address of std-d
    evaluate fn
    when "peak_area"
        perform rm-conv-peak-area
    when "peak_area_baseline"
        perform rm-conv-peak-area-baseline
    when "peak_area_u"
        perform rm-conv-peak-area-u
    when other
        perform rm-conv-peak-area-baseline-u
    end-evaluate
    perform check-status
    move val-d to got
    move 1 to j
    perform check-one
    if fn(length(trim(fn)) :1) = "u"
        move std-d to got
        move 2 to j
        perform check-one
    end-if.
do-resolution.
    move 0 to pk-index(1) pk-index(2)
    move pv(1) to pk-position(1)
    move pv(2) to pk-width(1)
    move pv(3) to pk-position(2)
    move pv(4) to pk-width(2)
    set RM-a to address of pk(1)
    set RM-b to address of pk(2)
    set RM-out-std to address of std-d
    move xv(1) to spv(1)
    move xv(2) to spv(2)
    move yv(1) to swv(1)
    move yv(2) to swv(2)
    set RM-std-position to address of sp-pair
    set RM-std-width to address of sw-pair
    if fn = "peak_resolution"
        perform rm-conv-peak-resolution
    else
        perform rm-conv-peak-resolution-u
    end-if
    perform check-status
    move val-d to got
    move 1 to j
    perform check-one
    if fn = "peak_resolution_u"
        move std-d to got
        move 2 to j
        perform check-one
    end-if.
do-noise.
    perform rm-conv-noise-std
    perform check-status
    move val-d to got
    move 1 to j
    perform check-one.
do-snr.
    move 0 to pk-index(1)
    move pv(1) to pk-prominence(1)
    set RM-peak to address of pk(1)
    move pv(2) to RM-noise
    move pv(3) to RM-std-prominence
    move pv(4) to RM-std-noise
    set RM-out-std to address of std-d
    if fn = "peak_snr"
        perform rm-conv-peak-snr
    else
        perform rm-conv-peak-snr-u
    end-if
    perform check-status
    move val-d to got
    move 1 to j
    perform check-one
    if fn = "peak_snr_u"
        move std-d to got
        move 2 to j
        perform check-one
    end-if.
*> One invalid input for each function: the status is not 0 and the detail names an argument.
expect-error.
    add 1 to checks
    if RM-STATUS = 0 or RM-DETAIL-FIELD(1:1) = space
        add 1 to fails
        display "FAIL invalid input " tok(1:8) " rc " RM-STATUS " field " RM-DETAIL-FIELD(1:12)
    end-if.
invalid-inputs.
    perform point-all
    move 0 to nxr nyr
    move 0 to RM-nx RM-ny RM-nbaseline RM-ncorrected
    move "x" to tok
    set RM-left to address of lr
    set RM-right to address of rr
    perform rm-conv-baseline-two-ranges
    perform expect-error
    move "y" to tok
    move 0 to RM-lambda
    move 0.1 to RM-p
    move 5 to RM-max-iter
    move 0.000001 to RM-tol
    set RM-y to address of ys
    perform rm-conv-baseline-asls
    perform expect-error
    set RM-blank to address of xs
    move 0 to RM-nblank
    move 1 to RM-scale
    perform rm-conv-baseline-blank
    perform expect-error
    set RM-limits to address of lim
    set RM-peaks to address of peaks-area
    set RM-work to address of wz
    perform rm-conv-find-peaks
    perform expect-error
    move 0 to RM-lo RM-hi
    perform rm-conv-peak-area
    perform expect-error
    perform rm-conv-peak-area-baseline
    perform expect-error
    set RM-std-y to address of std-one
    move 1 to RM-nstd-y
    perform rm-conv-peak-area-u
    perform expect-error
    perform rm-conv-peak-area-baseline-u
    perform expect-error
    perform rm-conv-noise-std
    perform expect-error
    move "std_" to tok
    perform invalid-peaks.
invalid-peaks.
    move 0 to pk-index(1) pk-index(2)
    move 1 to pk-position(1) pk-position(2)
    move 0 to pk-width(1) pk-width(2)
    set RM-a to address of pk(1)
    set RM-b to address of pk(2)
    move "widt" to tok
    perform rm-conv-peak-resolution
    perform expect-error
    move 1 to pk-prominence(1)
    set RM-peak to address of pk(1)
    move 0 to RM-noise
    move "nois" to tok
    perform rm-conv-peak-snr
    perform expect-error.
copy "RMCONV-CALLS.cpy".
