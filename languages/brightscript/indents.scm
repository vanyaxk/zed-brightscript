; A block is indented from its opening line to its closing keyword.
(function_declaration
  [
    "end function"
    "end sub"
  ] @end) @indent

(function_expression
  [
    "end function"
    "end sub"
  ] @end) @indent

(if_statement
  "end if" @end) @indent

(for_statement
  [
    "end for"
    "next"
  ] @end) @indent

(for_each_statement
  [
    "end for"
    "next"
  ] @end) @indent

(while_statement
  "end while" @end) @indent

(try_statement
  "end try" @end) @indent

(class_declaration
  "end class" @end) @indent

(interface_declaration
  "end interface" @end) @indent

(enum_declaration
  "end enum" @end) @indent

(namespace_declaration
  "end namespace" @end) @indent

(compile_if
  "#end if" @end) @indent

; These lines sit at the level of the line that opened the block. The `end if`
; keeps out `if a then b() else c()`, which is all on one line.
(if_statement
  (else_if_clause) @outdent
  "end if")

(if_statement
  (else_clause) @outdent
  "end if")

[
  (catch_clause)
  (compile_else_if)
  (compile_else)
] @outdent

(_ "[" "]" @end) @indent
(_ "?[" "]" @end) @indent
(_ "{" "}" @end) @indent
(_ "(" ")" @end) @indent
(_ "?(" ")" @end) @indent
