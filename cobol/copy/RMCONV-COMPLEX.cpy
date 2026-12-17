      *> RmConvComplex (two double, 16 bytes) and RmConvComplex_f32
      *> (two float, 8 bytes): scratch tables of 4096 items.
       01 RM-CONV-SCRATCH-TABLE.
          05 RM-SCRATCH OCCURS 4096 TIMES.
             10 RM-SCRATCH-RE          USAGE COMP-2.
             10 RM-SCRATCH-IM          USAGE COMP-2.
       01 RM-CONV-SCRATCH-TABLE-F32.
          05 RM-SCRATCH-F32 OCCURS 4096 TIMES.
             10 RM-SCRATCH-F32-RE      USAGE COMP-1.
             10 RM-SCRATCH-F32-IM      USAGE COMP-1.
