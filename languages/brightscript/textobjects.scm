[
  (function_declaration)
  (function_expression)
] @function.around

(function_declaration
  body: (block) @function.inside)

(function_expression
  body: (block) @function.inside)

[
  (class_declaration)
  (interface_declaration)
  (enum_declaration)
] @class.around

(class_declaration
  body: (class_body) @class.inside)

(interface_declaration
  body: (interface_body) @class.inside)

(enum_declaration
  body: (enum_body) @class.inside)

; One comment, not `(comment)+`: on a few thousand comment lines in a row that
; query does not finish.
(comment) @comment.around
