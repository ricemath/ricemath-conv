      *> Status codes, detail flags and modes of ricemath_conv.h.
      *> A status is a BINARY-LONG. Its low byte is the kind; the
      *> higher bits are the 1-based position of the argument.
       78 RM-CONV-OK                  VALUE 0.
       78 RM-CONV-INVALID-INPUT       VALUE 1.
       78 RM-CONV-NO-VALUE            VALUE 2.
       78 RM-CONV-NULL-POINTER        VALUE 3.
       78 RM-CONV-PANIC               VALUE 4.
       78 RM-CONV-UNKNOWN-ERROR       VALUE 5.
       78 RM-CONV-DETAIL-EXPECTED     VALUE 1.
       78 RM-CONV-DETAIL-FOUND        VALUE 2.
       78 RM-CONV-DETAIL-INDEX        VALUE 4.
       78 RM-CONV-DETAIL-EXPECTED-VAL VALUE 8.
       78 RM-CONV-DETAIL-FOUND-VAL    VALUE 16.
      *> Output modes of the functions that take a mode.
       78 RM-CONV-MODE-FULL           VALUE 0.
       78 RM-CONV-MODE-SAME           VALUE 1.
       78 RM-CONV-MODE-VALID          VALUE 2.
      *> Method codes of rm_conv_method_cost and rm_conv_choose_method.
       78 RM-CONV-METHOD-DIRECT       VALUE 0.
       78 RM-CONV-METHOD-FFT          VALUE 1.
       78 RM-CONV-METHOD-OVERLAP-ADD  VALUE 2.
