; The code of a <script> element, in a CDATA section or as plain text.
; type="text/brighterscript" is BrighterScript. Any other type, and a <script>
; with no attributes at all, is BrightScript.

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

(element
  (STag
    (Name) @_tag
    .
    ">")
  (content
    [
      (CDSect
        (CData) @injection.content)
      (CharData) @injection.content
    ])
  (#eq? @_tag "script")
  (#set! injection.language "BrightScript"))
