; XML declaration: <?xml version="1.0" encoding="utf-8" ?>
"xml" @keyword

[
  "version"
  "encoding"
  "standalone"
] @property

(VersionNum) @number

(EncName) @string.special

(PI) @embedded

(PI
  (PITarget) @keyword)

; Tags
(STag
  (Name) @tag)

(ETag
  (Name) @tag)

(EmptyElemTag
  (Name) @tag)

; Attributes
(Attribute
  (Name) @property)

(Attribute
  (AttValue) @string)

; <function name="reload" /> in <interface>, and the handler in onChange="onTitleChange"
(EmptyElemTag
  (Name) @_tag
  (Attribute
    (Name) @_attribute
    (AttValue) @function)
  (#eq? @_tag "function")
  (#eq? @_attribute "name"))

(Attribute
  (Name) @_attribute
  (AttValue) @function
  (#eq? @_attribute "onChange"))

; &amp; and &#10;
[
  (EntityRef)
  (CharRef)
] @constant

; <![CDATA[ and ]]>. What is between them is highlighted as BrightScript, see injections.scm.
(CDSect
  (CDStart) @punctuation.special
  "]]>" @punctuation.special)

[
  "<?"
  "?>"
  "<"
  ">"
  "</"
  "/>"
] @punctuation.bracket

"=" @operator

(Comment) @comment
