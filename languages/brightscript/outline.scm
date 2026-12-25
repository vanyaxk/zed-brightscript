(function_declaration
  [
    "public"
    "private"
    "protected"
    "override"
  ]* @context
  [
    "function"
    "sub"
  ] @context
  name: (identifier) @name) @item

(method_signature
  [
    "function"
    "sub"
  ] @context
  name: (identifier) @name) @item

(class_declaration
  "class" @context
  name: (identifier) @name) @item

(interface_declaration
  "interface" @context
  name: (identifier) @name) @item

(namespace_declaration
  "namespace" @context
  name: (path) @name) @item

(enum_declaration
  "enum" @context
  name: (identifier) @name) @item

(enum_member
  name: (identifier) @name) @item

(const_declaration
  "const" @context
  name: (identifier) @name) @item

(type_declaration
  [
    "type"
    "alias"
  ] @context
  name: (identifier) @name) @item

(field
  name: (identifier) @name) @item
