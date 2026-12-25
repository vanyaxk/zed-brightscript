; Adapted from the highlight queries of ombu's BrightScript grammar (MIT).
; Zed applies the last matching pattern, so general rules come first.

(comment) @comment

; Names

(identifier) @variable

((identifier) @variable.special
  (#match? @variable.special "^(?i:m|super)$"))

((identifier) @constant
  (#match? @constant "^_*[A-Z][A-Z0-9_]+$"))

(parameter
  name: (identifier) @variable.parameter)

(member_expression
  member: (identifier) @property)

(attribute_expression
  attribute: (identifier) @attribute)

(field
  name: (identifier) @property)

(const_declaration
  name: (identifier) @constant)

(compile_constant
  name: (identifier) @constant)

(compile_if
  condition: (identifier) @constant)

(compile_else_if
  condition: (identifier) @constant)

(label
  name: (identifier) @label)

(goto_statement
  label: (identifier) @label)

; Types

(path
  (identifier) @namespace)

(type
  (path
    (identifier) @type
    .))

((type
  (path
    .
    (identifier) @type.builtin
    .))
  (#match? @type.builtin
    "^(?i:boolean|double|dynamic|float|integer|interface|longinteger|object|string|void)$"))

(class_declaration
  name: (identifier) @type)

(interface_declaration
  name: (identifier) @type)

(enum_declaration
  name: (identifier) @type)

(type_declaration
  name: (identifier) @type)

(enum_member
  name: (identifier) @variant)

(new_expression
  class: (path
    (identifier) @constructor
    .))

; Functions

(function_declaration
  name: (identifier) @function)

(class_body
  (function_declaration
    name: (identifier) @function.method))

(method_signature
  name: (identifier) @function.method)

((function_declaration
  name: (identifier) @constructor)
  (#match? @constructor "^(?i:new)$"))

(call
  function: (identifier) @function)

((call
  function: (identifier) @function.builtin)
  (#match? @function.builtin
    "^(?i:abs|asc|atn|box|cdbl|chr|cint|copyfile|cos|createdirectory|createobject|csng|deletedirectory|deletefile|eval|exp|findmemberfunction|fix|formatdrive|formatjson|getglobalaa|getinterface|getlastruncompileerror|getlastrunruntimeerror|instr|int|lcase|left|len|listdir|log|matchfiles|mid|movefile|objfun|parsejson|pos|readasciifile|rebootsystem|right|rnd|run|rungarbagecollector|sgn|sin|sleep|sqr|str|stri|string|stringi|strtoi|substitute|tab|tan|tr|type|ucase|uptime|val|wait|writeasciifile)$"))

((call
  function: (identifier) @variable.special)
  (#match? @variable.special "^(?i:super)$"))

(call
  function: (member_expression
    member: (identifier) @function.method))

(callfunc_expression
  function: (identifier) @function.method)

(template_string
  tag: (identifier) @function)

; Literals

[
  (string)
  (template_string)
] @string

(escape_sequence) @string.escape

(interpolation) @embedded

(regex) @string.regex

(pair
  key: [
    (identifier)
    (string)
  ] @property)

[
  (integer)
  (float)
] @number

(boolean) @boolean

(invalid) @constant.builtin

((identifier) @constant.builtin
  (#match? @constant.builtin
    "^(FUNCTION_NAME|LINE_NUM|PKG_LOCATION|PKG_PATH|SOURCE_FILE_PATH|SOURCE_FUNCTION_NAME|SOURCE_LINE_NUM|SOURCE_LOCATION|SOURCE_NAMESPACE_NAME|SOURCE_NAMESPACE_ROOT_NAME)$"))

(message) @string

; Keywords

[
  "alias"
  "catch"
  "class"
  "const"
  "continue"
  "dim"
  "each"
  "else"
  "else if"
  "end"
  "end class"
  "end enum"
  "end for"
  "end function"
  "end if"
  "end interface"
  "end namespace"
  "end sub"
  "end try"
  "end while"
  "enum"
  "exit for"
  "exit while"
  "extends"
  "for"
  "function"
  "goto"
  "if"
  "import"
  "in"
  "interface"
  "library"
  "namespace"
  "next"
  "optional"
  "override"
  "print"
  "private"
  "protected"
  "public"
  "return"
  "step"
  "stop"
  "sub"
  "then"
  "throw"
  "to"
  "try"
  "type"
  "typecast"
  "while"
] @keyword

(print_statement
  "?" @keyword)

[
  "and"
  "as"
  "mod"
  "new"
  "not"
  "or"
] @keyword.operator

(type
  "function" @type.builtin)

(type
  "sub" @type.builtin)

[
  "#const"
  "#else"
  "#else if"
  "#end if"
  "#error"
  "#if"
] @preproc

; Signs

[
  "*"
  "*="
  "+"
  "++"
  "+="
  "-"
  "--"
  "-="
  "/"
  "/="
  "<"
  "<<"
  "<<="
  "<="
  "<>"
  "="
  ">"
  ">="
  ">>"
  ">>="
  "??"
  "\\"
  "\\="
  "^"
  "@"
  "?@"
] @operator

[
  ","
  "."
  ":"
  ";"
  "?."
  "@."
] @punctuation.delimiter

(ternary_expression
  [
    ":"
    "?"
  ] @operator)

[
  "("
  ")"
  "?("
  "?["
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

; Last, so that the general rules for "@" and "}" above do not win.

(annotation
  "@" @attribute
  name: (path
    (identifier) @attribute))

(interpolation
  [
    "${"
    "}"
  ] @punctuation.special)
