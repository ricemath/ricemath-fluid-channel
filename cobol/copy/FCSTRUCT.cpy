      *> Structs of the C header, double versions. Each has the same
      *> size and layout as the C struct (the filler is the C padding).
       01 FC-SECTION.
          05 FC-SECTION-WIDTH         COMP-2 VALUE 0.
          05 FC-SECTION-BOTTOM-WIDTH  COMP-2 VALUE 0.
          05 FC-SECTION-SIDE-SLOPE    COMP-2 VALUE 0.
          05 FC-SECTION-DIAMETER      COMP-2 VALUE 0.
          05 FC-SECTION-KIND          BINARY-LONG VALUE 0.
          05 FILLER                   BINARY-LONG VALUE 0.
       01 FC-REACH.
          05 FC-REACH-DISCHARGE       COMP-2 VALUE 0.
          05 FC-REACH-N               COMP-2 VALUE 0.
          05 FC-REACH-SLOPE           COMP-2 VALUE 0.
          05 FC-REACH-K               COMP-2 VALUE 0.
          05 FC-REACH-G               COMP-2 VALUE 0.
       01 FC-CULVERT.
          05 FC-CULVERT-DIAMETER      COMP-2 VALUE 0.
          05 FC-CULVERT-SPAN          COMP-2 VALUE 0.
          05 FC-CULVERT-RISE          COMP-2 VALUE 0.
          05 FC-CULVERT-LENGTH        COMP-2 VALUE 0.
          05 FC-CULVERT-N             COMP-2 VALUE 0.
          05 FC-CULVERT-ENTRANCE-LOSS COMP-2 VALUE 0.
          05 FC-CULVERT-BARREL        BINARY-LONG VALUE 0.
          05 FILLER                   BINARY-LONG VALUE 0.
       01 FC-ERROR-DETAIL.
          05 FC-DETAIL-CODE           BINARY-LONG VALUE 0.
          05 FC-DETAIL-SET            BINARY-LONG UNSIGNED VALUE 0.
          05 FC-DETAIL-EXPECTED       BINARY-DOUBLE UNSIGNED VALUE 0.
          05 FC-DETAIL-FOUND          BINARY-DOUBLE UNSIGNED VALUE 0.
          05 FC-DETAIL-INDEX          BINARY-DOUBLE UNSIGNED VALUE 0.
          05 FC-DETAIL-EXPECTED-VALUE COMP-2 VALUE 0.
          05 FC-DETAIL-FOUND-VALUE    COMP-2 VALUE 0.
          05 FC-DETAIL-FIELD          PIC X(32) VALUE LOW-VALUES.
          05 FC-DETAIL-REASON         PIC X(128) VALUE LOW-VALUES.
