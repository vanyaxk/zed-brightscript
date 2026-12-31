; The code of a <script> element, in a CDATA section or as plain text.
; type="text/brighterscript" is BrighterScript, any other type is BrightScript.

(element
  (STag
    (Name) @_tag
    (Attribute
      (Name) @_attribute
      (AttValue) @_type))
  (content
    [
      (CDSect
        (CData) @injection.content)
      (CharData) @injection.content
    ])
  (#eq? @_tag "script")
  (#eq? @_attribute "type")
  (#not-match? @_type "(?i)brighterscript")
  (#set! injection.language "BrightScript"))

(element
  (STag
    (Name) @_tag
    (Attribute
      (Name) @_attribute
      (AttValue) @_type))
  (content
    [
      (CDSect
        (CData) @injection.content)
      (CharData) @injection.content
    ])
  (#eq? @_tag "script")
  (#eq? @_attribute "type")
  (#match? @_type "(?i)brighterscript")
  (#set! injection.language "BrighterScript"))
