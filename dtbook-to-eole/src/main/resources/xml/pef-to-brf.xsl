<?xml version="1.0" encoding="UTF-8"?>
<!--
    Convert a PEF document into a BRF file (braille patterns replaced by ASCII braille
    characters), one line per PEF row (CRLF), one form feed per PEF page, and a final
    CRLF at the end of the file.

    Parameter "target-code" selects the ASCII braille code: 'us' (US ASCII braille)
    or 'fr' (FR ASCII braille). The output encoding (UTF-8 for 'us', windows-1252 for
    'fr') is set on the p:store step that saves the result, not here.
-->
<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
                xmlns:xs="http://www.w3.org/2001/XMLSchema"
                xmlns:map="http://www.w3.org/2005/xpath-functions/map"
                xmlns:brf="http://www.daisy.org/pipeline/modules/dtbook-cleaner/pef-to-brf"
                xmlns:pef="http://www.daisy.org/ns/2008/pef"
                exclude-result-prefixes="#all"
                version="2.0">

  <xsl:output method="text" indent="no"/>

  <!-- 'us' = US ASCII braille code, 'fr' = FR ASCII braille code -->
  <xsl:param name="target-code" as="xs:string" select="'us'"/>

  <!-- US ASCII braille code -->
  <xsl:variable name="charmap-us" as="map(xs:string, xs:string)">
    <xsl:map>
      <xsl:map-entry key="codepoints-to-string(10240)" select="' '"/>
      <xsl:map-entry key="codepoints-to-string(10241)" select="'a'"/>
      <xsl:map-entry key="codepoints-to-string(10242)" select="'1'"/>
      <xsl:map-entry key="codepoints-to-string(10243)" select="'b'"/>
      <xsl:map-entry key="codepoints-to-string(10244)" select="''''"/>
      <xsl:map-entry key="codepoints-to-string(10245)" select="'k'"/>
      <xsl:map-entry key="codepoints-to-string(10246)" select="'2'"/>
      <xsl:map-entry key="codepoints-to-string(10247)" select="'l'"/>
      <xsl:map-entry key="codepoints-to-string(10248)" select="'@'"/>
      <xsl:map-entry key="codepoints-to-string(10249)" select="'c'"/>
      <xsl:map-entry key="codepoints-to-string(10250)" select="'i'"/>
      <xsl:map-entry key="codepoints-to-string(10251)" select="'f'"/>
      <xsl:map-entry key="codepoints-to-string(10252)" select="'/'"/>
      <xsl:map-entry key="codepoints-to-string(10253)" select="'m'"/>
      <xsl:map-entry key="codepoints-to-string(10254)" select="'s'"/>
      <xsl:map-entry key="codepoints-to-string(10255)" select="'p'"/>
      <xsl:map-entry key="codepoints-to-string(10256)" select="'&quot;'"/>
      <xsl:map-entry key="codepoints-to-string(10257)" select="'e'"/>
      <xsl:map-entry key="codepoints-to-string(10258)" select="'3'"/>
      <xsl:map-entry key="codepoints-to-string(10259)" select="'h'"/>
      <xsl:map-entry key="codepoints-to-string(10260)" select="'9'"/>
      <xsl:map-entry key="codepoints-to-string(10261)" select="'o'"/>
      <xsl:map-entry key="codepoints-to-string(10262)" select="'6'"/>
      <xsl:map-entry key="codepoints-to-string(10263)" select="'r'"/>
      <xsl:map-entry key="codepoints-to-string(10264)" select="'^'"/>
      <xsl:map-entry key="codepoints-to-string(10265)" select="'d'"/>
      <xsl:map-entry key="codepoints-to-string(10266)" select="'j'"/>
      <xsl:map-entry key="codepoints-to-string(10267)" select="'g'"/>
      <xsl:map-entry key="codepoints-to-string(10268)" select="'>'"/>
      <xsl:map-entry key="codepoints-to-string(10269)" select="'n'"/>
      <xsl:map-entry key="codepoints-to-string(10270)" select="'t'"/>
      <xsl:map-entry key="codepoints-to-string(10271)" select="'q'"/>
      <xsl:map-entry key="codepoints-to-string(10272)" select="','"/>
      <xsl:map-entry key="codepoints-to-string(10273)" select="'*'"/>
      <xsl:map-entry key="codepoints-to-string(10274)" select="'5'"/>
      <xsl:map-entry key="codepoints-to-string(10275)" select="'&lt;'"/>
      <xsl:map-entry key="codepoints-to-string(10276)" select="'-'"/>
      <xsl:map-entry key="codepoints-to-string(10277)" select="'u'"/>
      <xsl:map-entry key="codepoints-to-string(10278)" select="'8'"/>
      <xsl:map-entry key="codepoints-to-string(10279)" select="'v'"/>
      <xsl:map-entry key="codepoints-to-string(10280)" select="'.'"/>
      <xsl:map-entry key="codepoints-to-string(10281)" select="'%'"/>
      <xsl:map-entry key="codepoints-to-string(10282)" select="'['"/>
      <xsl:map-entry key="codepoints-to-string(10283)" select="'$'"/>
      <xsl:map-entry key="codepoints-to-string(10284)" select="'+'"/>
      <xsl:map-entry key="codepoints-to-string(10285)" select="'x'"/>
      <xsl:map-entry key="codepoints-to-string(10286)" select="'!'"/>
      <xsl:map-entry key="codepoints-to-string(10287)" select="'&amp;'"/>
      <xsl:map-entry key="codepoints-to-string(10288)" select="';'"/>
      <xsl:map-entry key="codepoints-to-string(10289)" select="':'"/>
      <xsl:map-entry key="codepoints-to-string(10290)" select="'4'"/>
      <xsl:map-entry key="codepoints-to-string(10291)" select="'\'"/>
      <xsl:map-entry key="codepoints-to-string(10292)" select="'0'"/>
      <xsl:map-entry key="codepoints-to-string(10293)" select="'z'"/>
      <xsl:map-entry key="codepoints-to-string(10294)" select="'7'"/>
      <xsl:map-entry key="codepoints-to-string(10295)" select="'('"/>
      <xsl:map-entry key="codepoints-to-string(10296)" select="'_'"/>
      <xsl:map-entry key="codepoints-to-string(10297)" select="'?'"/>
      <xsl:map-entry key="codepoints-to-string(10298)" select="'w'"/>
      <xsl:map-entry key="codepoints-to-string(10299)" select="']'"/>
      <xsl:map-entry key="codepoints-to-string(10300)" select="'#'"/>
      <xsl:map-entry key="codepoints-to-string(10301)" select="'y'"/>
      <xsl:map-entry key="codepoints-to-string(10302)" select="')'"/>
      <xsl:map-entry key="codepoints-to-string(10303)" select="'='"/>
    </xsl:map>
  </xsl:variable>

  <!-- FR ASCII braille code -->
  <xsl:variable name="charmap-fr" as="map(xs:string, xs:string)">
    <xsl:map>
      <xsl:map-entry key="codepoints-to-string(10240)" select="' '"/>
      <xsl:map-entry key="codepoints-to-string(10241)" select="'a'"/>
      <xsl:map-entry key="codepoints-to-string(10242)" select="','"/>
      <xsl:map-entry key="codepoints-to-string(10243)" select="'b'"/>
      <xsl:map-entry key="codepoints-to-string(10244)" select="''''"/>
      <xsl:map-entry key="codepoints-to-string(10245)" select="'k'"/>
      <xsl:map-entry key="codepoints-to-string(10246)" select="';'"/>
      <xsl:map-entry key="codepoints-to-string(10247)" select="'l'"/>
      <xsl:map-entry key="codepoints-to-string(10248)" select="'^'"/>
      <xsl:map-entry key="codepoints-to-string(10249)" select="'c'"/>
      <xsl:map-entry key="codepoints-to-string(10250)" select="'i'"/>
      <xsl:map-entry key="codepoints-to-string(10251)" select="'f'"/>
      <xsl:map-entry key="codepoints-to-string(10252)" select="'/'"/>
      <xsl:map-entry key="codepoints-to-string(10253)" select="'m'"/>
      <xsl:map-entry key="codepoints-to-string(10254)" select="'s'"/>
      <xsl:map-entry key="codepoints-to-string(10255)" select="'p'"/>
      <xsl:map-entry key="codepoints-to-string(10256)" select="'_'"/>
      <xsl:map-entry key="codepoints-to-string(10257)" select="'e'"/>
      <xsl:map-entry key="codepoints-to-string(10258)" select="':'"/>
      <xsl:map-entry key="codepoints-to-string(10259)" select="'h'"/>
      <xsl:map-entry key="codepoints-to-string(10260)" select="'*'"/>
      <xsl:map-entry key="codepoints-to-string(10261)" select="'o'"/>
      <xsl:map-entry key="codepoints-to-string(10262)" select="'!'"/>
      <xsl:map-entry key="codepoints-to-string(10263)" select="'r'"/>
      <xsl:map-entry key="codepoints-to-string(10264)" select="'¤'"/>
      <xsl:map-entry key="codepoints-to-string(10265)" select="'d'"/>
      <xsl:map-entry key="codepoints-to-string(10266)" select="'j'"/>
      <xsl:map-entry key="codepoints-to-string(10267)" select="'g'"/>
      <xsl:map-entry key="codepoints-to-string(10268)" select="'@'"/>
      <xsl:map-entry key="codepoints-to-string(10269)" select="'n'"/>
      <xsl:map-entry key="codepoints-to-string(10270)" select="'t'"/>
      <xsl:map-entry key="codepoints-to-string(10271)" select="'q'"/>
      <xsl:map-entry key="codepoints-to-string(10272)" select="'`'"/>
      <xsl:map-entry key="codepoints-to-string(10273)" select="'â'"/>
      <xsl:map-entry key="codepoints-to-string(10274)" select="'?'"/>
      <xsl:map-entry key="codepoints-to-string(10275)" select="'ê'"/>
      <xsl:map-entry key="codepoints-to-string(10276)" select="'-'"/>
      <xsl:map-entry key="codepoints-to-string(10277)" select="'u'"/>
      <xsl:map-entry key="codepoints-to-string(10278)" select="'('"/>
      <xsl:map-entry key="codepoints-to-string(10279)" select="'v'"/>
      <xsl:map-entry key="codepoints-to-string(10280)" select="'¨'"/>
      <xsl:map-entry key="codepoints-to-string(10281)" select="'î'"/>
      <xsl:map-entry key="codepoints-to-string(10282)" select="'9'"/>
      <xsl:map-entry key="codepoints-to-string(10283)" select="'ë'"/>
      <xsl:map-entry key="codepoints-to-string(10284)" select="'%'"/>
      <xsl:map-entry key="codepoints-to-string(10285)" select="'x'"/>
      <xsl:map-entry key="codepoints-to-string(10286)" select="'è'"/>
      <xsl:map-entry key="codepoints-to-string(10287)" select="'ç'"/>
      <xsl:map-entry key="codepoints-to-string(10288)" select="'2'"/>
      <xsl:map-entry key="codepoints-to-string(10289)" select="'û'"/>
      <xsl:map-entry key="codepoints-to-string(10290)" select="'.'"/>
      <xsl:map-entry key="codepoints-to-string(10291)" select="'ü'"/>
      <xsl:map-entry key="codepoints-to-string(10292)" select="')'"/>
      <xsl:map-entry key="codepoints-to-string(10293)" select="'z'"/>
      <xsl:map-entry key="codepoints-to-string(10294)" select="'&quot;'"/>
      <xsl:map-entry key="codepoints-to-string(10295)" select="'à'"/>
      <xsl:map-entry key="codepoints-to-string(10296)" select="'|'"/>
      <xsl:map-entry key="codepoints-to-string(10297)" select="'ô'"/>
      <xsl:map-entry key="codepoints-to-string(10298)" select="'w'"/>
      <xsl:map-entry key="codepoints-to-string(10299)" select="'ï'"/>
      <xsl:map-entry key="codepoints-to-string(10300)" select="'0'"/>
      <xsl:map-entry key="codepoints-to-string(10301)" select="'y'"/>
      <xsl:map-entry key="codepoints-to-string(10302)" select="'ù'"/>
      <xsl:map-entry key="codepoints-to-string(10303)" select="'é'"/>
    </xsl:map>
  </xsl:variable>

  <xsl:variable name="crlf" select="codepoints-to-string((13, 10))"/>
  <!-- the form feed character (U+000C) is not a valid XML 1.0 character, so it cannot be
       written as a character reference in this stylesheet nor built with codepoints-to-string:
       it is read from the XML 1.1 resource brf-form-feed.xml -->
  <xsl:variable name="form-feed" select="string(document('brf-form-feed.xml')/*)"/>

  <!-- map each braille pattern of a PEF row to its ASCII braille character;
       characters with no mapping are dropped -->
  <!-- <xsl:function name="brf:row" as="xs:string">
    <xsl:param name="row" as="element()"/>
    <xsl:param name="charmap" as="map(xs:string, xs:string)"/>
    <xsl:sequence select="string-join(
                            for $cp in string-to-codepoints(string($row))
                            return if (map:contains($charmap, codepoints-to-string($cp)))
                                    then map:get($charmap, codepoints-to-string($cp))
                                    else '',
                            '')"/>
  </xsl:function> -->
  
  <xsl:template match="node()|@*">
    <xsl:apply-templates select="node()|@*"/>
  </xsl:template>

  <xsl:template match="/"><xsl:apply-templates select="node()|@*"/></xsl:template>

  <xsl:template match="pef:page">
    <xsl:apply-templates select="node()|@*"/><xsl:value-of select="$form-feed"/>
  </xsl:template>

  <xsl:template match="pef:row">
    <xsl:apply-templates select="text()" mode="convert"/><xsl:value-of select="$crlf"/>
  </xsl:template>

  <xsl:variable name="charmap" select="if ($target-code = 'fr') then $charmap-fr else $charmap-us"/>
  <xsl:template match="text()" mode="convert">
    <xsl:message select="concat('Converting text node to ASCII braille', .)"/>
    <xsl:for-each select="string-to-codepoints(.)">
      <xsl:variable name="cp" select="."/>
      <xsl:if test="map:contains($charmap, codepoints-to-string($cp))">
        <xsl:value-of select="map:get($charmap, codepoints-to-string($cp))"/>
      </xsl:if>
    </xsl:for-each>
  </xsl:template>

<!-- 


  <xsl:template match="/">
    <xsl:variable name="charmap" select="if ($target-code = 'fr') then $charmap-fr else $charmap-us"/>
    <xsl:value-of select="string-join(
                            for $page in //*[local-name() = 'page']
                            return string-join(
                                     for $row in $page//*[local-name() = 'row']
                                     return brf:row($row, $charmap) || $crlf,
                                     '')
                              || $form-feed,
                            '')
                      || $crlf"/>
  </xsl:template> -->

</xsl:stylesheet>
