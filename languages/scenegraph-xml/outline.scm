; Each element, with its first attribute: `component name="MainScene"`,
; `field id="title"`, `Label id="titleLabel"`.
(element
  (STag
    (Name) @name
    .
    (Attribute)? @context)) @item

(element
  (EmptyElemTag
    (Name) @name
    .
    (Attribute)? @context)) @item
