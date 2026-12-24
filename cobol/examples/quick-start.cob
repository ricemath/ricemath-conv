       >>SOURCE FORMAT FREE
identification division.
program-id. quick-start.
environment division.
configuration section.
repository. function all intrinsic.
data division.
working-storage section.
copy "RMCONV-ARGS.cpy".
copy "RMCONV-DETAIL.cpy".
01 signal-buffer. 02 sv usage float-long occurs 3.
01 kernel-buffer. 02 kv usage float-long occurs 2.
01 empty-kernel usage float-long.
01 out-buffer. 02 ov usage float-long occurs 4.
01 written usage binary-double unsigned.
01 shown pic -9.9.
01 i pic 9.
01 field-text pic x(32).
01 reason-text pic x(128).
procedure division.
main.
    move 1 to sv(1) kv(1) kv(2)
    move 2 to sv(2)
    move 3 to sv(3)
    set RM-x to address of signal-buffer
    set RM-k to address of kernel-buffer
    set RM-out to address of out-buffer
    set RM-written to address of written
    set RM-detail to address of RM-CONV-DETAIL
    move 3 to RM-nx
    move 2 to RM-nk
    move 4 to RM-nout
    move 0 to RM-mode
    perform rm-conv-convolve
    display "status=" RM-STATUS
    display "convolve=" with no advancing
    perform varying i from 1 by 1 until i > written
        move ov(i) to shown
        display trim(shown) " " with no advancing
    end-perform
    display " "
    set RM-k to address of empty-kernel
    move 0 to RM-nk
    perform rm-conv-convolve
    display "status=" RM-STATUS
    unstring RM-DETAIL-FIELD delimited by x"00" into field-text
    unstring RM-DETAIL-REASON delimited by x"00" into reason-text
    display trim(field-text) ": " trim(reason-text)
    stop run returning 0.
copy "RMCONV-CALLS.cpy".
