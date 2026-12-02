<?xml version="1.0" encoding="UTF-8"?>
<!--
    Normalize the heading levels of a XHTML document (the dtbook-to-html export starts its
    headings at h3). A heading labels its parent section, so the "parent heading" of a heading
    is the heading of the nearest ancestor section that has one. The new rank of a heading is
    the rank of its parent heading + 1 (capped at h6), and a heading with no titled ancestor
    section becomes h1. This is equivalent to min(count(titled ancestor sections) + 1, 6),
    where "titled ancestor sections" are the ancestor sectioning elements (section, article,
    aside, nav, body), excluding the heading's own section, that contain a heading.
-->
<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
                xmlns:xs="http://www.w3.org/2001/XMLSchema"
                xmlns="http://www.w3.org/1999/xhtml"
                xpath-default-namespace="http://www.w3.org/1999/xhtml"
                exclude-result-prefixes="#all"
                version="2.0">

    <xsl:template match="@*|node()">
        <xsl:copy>
            <xsl:apply-templates select="@*|node()"/>
        </xsl:copy>
    </xsl:template>

    <xsl:template match="h1|h2|h3|h4|h5|h6">
        <xsl:variable name="titled-parent-sections"
                      select="ancestor::*[self::body or self::section or self::article or self::aside or self::nav or self::div]
                                        [h1|h2|h3|h4|h5|h6]
                              except parent::*[self::body or self::section or self::article or self::aside or self::nav or self::div]"/>
        <xsl:variable name="level" as="xs:integer" select="min((count($titled-parent-sections) + 1, 6))"/>
        <xsl:element name="h{$level}" namespace="http://www.w3.org/1999/xhtml">
            <xsl:copy-of select="@*"/>
            <xsl:apply-templates select="node()"/>
        </xsl:element>
    </xsl:template>

</xsl:stylesheet>
