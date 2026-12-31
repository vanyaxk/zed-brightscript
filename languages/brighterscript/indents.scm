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

; `else`, `else if`, `catch` and `#else` are moved back by `decrease_indent_pattern`
; in config.toml. An `@outdent` here would also end the block around the `if` at
; the second `else if` of a chain.

(_ "[" "]" @end) @indent
(_ "?[" "]" @end) @indent
(_ "{" "}" @end) @indent
(_ "(" ")" @end) @indent
(_ "?(" ")" @end) @indent
