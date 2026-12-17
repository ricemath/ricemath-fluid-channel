      *> A float passed BY VALUE from COBOL arrives as a double, which a C
      *> function that takes float reads wrongly. To pass a float, move it to
      *> FC-F32-VALUE-n and pass FC-F32-BY-VALUE-n BY VALUE: the four bytes of
      *> the float sit in the low half of the double, where C reads a float.
       01 FC-F32-ARG-1.
          05 FC-F32-VALUE-1 COMP-1 VALUE 0.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FC-F32-BY-VALUE-1 REDEFINES FC-F32-ARG-1 COMP-2.
       01 FC-F32-ARG-2.
          05 FC-F32-VALUE-2 COMP-1 VALUE 0.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FC-F32-BY-VALUE-2 REDEFINES FC-F32-ARG-2 COMP-2.
       01 FC-F32-ARG-3.
          05 FC-F32-VALUE-3 COMP-1 VALUE 0.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FC-F32-BY-VALUE-3 REDEFINES FC-F32-ARG-3 COMP-2.
       01 FC-F32-ARG-4.
          05 FC-F32-VALUE-4 COMP-1 VALUE 0.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FC-F32-BY-VALUE-4 REDEFINES FC-F32-ARG-4 COMP-2.
       01 FC-F32-ARG-5.
          05 FC-F32-VALUE-5 COMP-1 VALUE 0.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FC-F32-BY-VALUE-5 REDEFINES FC-F32-ARG-5 COMP-2.
       01 FC-F32-ARG-6.
          05 FC-F32-VALUE-6 COMP-1 VALUE 0.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FC-F32-BY-VALUE-6 REDEFINES FC-F32-ARG-6 COMP-2.
       01 FC-F32-ARG-7.
          05 FC-F32-VALUE-7 COMP-1 VALUE 0.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FC-F32-BY-VALUE-7 REDEFINES FC-F32-ARG-7 COMP-2.
       01 FC-F32-ARG-8.
          05 FC-F32-VALUE-8 COMP-1 VALUE 0.
          05 FILLER PIC X(4) VALUE LOW-VALUES.
       01 FC-F32-BY-VALUE-8 REDEFINES FC-F32-ARG-8 COMP-2.
