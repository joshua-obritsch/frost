%%

\s+        /* skip whitespace */

\d+        return 'NUMBER'

[+\-]      return 'ADDITIVE_OPERATOR'
[*/]       return 'MULTIPLICATIVE_OPERATOR'
