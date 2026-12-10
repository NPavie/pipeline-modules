<?xml version="1.0" encoding="UTF-8"?>
<xsl:stylesheet version="2.0"
    xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
    xmlns:xs="http://www.w3.org/2001/XMLSchema"
    xmlns:avh="http://www.daisy.org/ns/pipeline/avh"
    xmlns="http://www.daisy.org/z3986/2005/dtbook/"
    xpath-default-namespace="http://www.daisy.org/z3986/2005/dtbook/"
    exclude-result-prefixes="#all">
    <!-- The DTBook namespace is the DEFAULT namespace of this stylesheet (not a "dtb:" prefix)
         so that the injected elements are created prefix-less and serialized like the rest of the
         document; xpath-default-namespace makes the unprefixed names in patterns/selects match
         the DTBook namespace -->

    <!-- Sentences per page: a pagenum is added at every $sPerPage-th sentence of the current page -->
    <xsl:variable name="sPerPage" select="18"/>

    <!-- Sentences that count towards the page counter: sent elements with an id that are not
         inside a heading and not inside the frontmatter doctitle (document order) -->
    <xsl:variable name="pageable-sents"
                  select="//sent[@id][not(ancestor::*[self::h1 or self::h2 or self::h3 or self::h4 or self::h5 or self::h6 or self::doctitle[parent::frontmatter]])]"/>

    <!--
        A page break is inserted at the frontmatter doctitle (page 1) and at every heading, and the
        sentence counter is RESET at each of these breakpoints: a pagenum is added at every
        $sPerPage-th sentence of the current page. The sentences at which a pagenum is added are
        therefore the pageable sentences whose index relative to the nearest preceding breakpoint
        (frontmatter doctitle or heading) is a multiple of $sPerPage.
    -->
    <xsl:variable name="fired-sents" select="$pageable-sents[avh:relative-sent-index(.) mod $sPerPage = 0]"/>

    <!-- Index of a pageable sentence relative to the nearest preceding page breakpoint
         (frontmatter doctitle or heading): 1 for the first sentence after a breakpoint -->
    <xsl:function name="avh:relative-sent-index" as="xs:integer">
        <xsl:param name="s" as="element(sent)"/>
        <xsl:variable name="breakpoint"
                      select="($s/preceding::doctitle[parent::frontmatter]
                              | $s/preceding::h1 | $s/preceding::h2 | $s/preceding::h3
                              | $s/preceding::h4 | $s/preceding::h5 | $s/preceding::h6)[last()]"/>
        <xsl:variable name="sents-before-breakpoint"
                      select="if (exists($breakpoint)) then count($pageable-sents[. &lt;&lt; $breakpoint]) else 0"/>
        <xsl:sequence select="count($pageable-sents[. &lt;&lt; $s]) + 1 - $sents-before-breakpoint"/>
    </xsl:function>

    <!--
        Page numbers are a running counter over the insertion points (frontmatter doctitle,
        each heading, each fired sentence), so they are strictly increasing and the
        generated ids are unique:
            page(X) = 1 + number of insertion points preceding X
    -->
    <xsl:template name="page-number">
        <xsl:variable name="page" as="xs:integer"
                      select="1 + count(preceding::doctitle[parent::frontmatter])
                              + count(preceding::h1|preceding::h2|preceding::h3|preceding::h4|preceding::h5|preceding::h6)
                              + count($fired-sents intersect preceding::sent)"/>
        <xsl:sequence select="$page"/>
    </xsl:template>

    <xsl:template match="/">
        <xsl:copy>
            <xsl:apply-templates select="@*|node()" mode="add-pages-if-not-present"/>
        </xsl:copy>
    </xsl:template>

    <!-- First page number (1) at the frontmatter doctitle; also resets the sentence counter -->
    <xsl:template match="frontmatter/doctitle" mode="add-pages-if-not-present">
        <xsl:copy>
            <xsl:apply-templates select="@*" mode="add-pages-if-not-present"/>
            <pagenum page="normal" id="pagenum_1">1</pagenum>
            <xsl:apply-templates select="node()" mode="add-pages-if-not-present"/>
        </xsl:copy>
    </xsl:template>

    <!-- A page number at the beginning of each heading, before the heading's sentence;
         also resets the sentence counter -->
    <xsl:template match="h1|h2|h3|h4|h5|h6" mode="add-pages-if-not-present">
        <xsl:copy>
            <xsl:apply-templates select="@*" mode="add-pages-if-not-present"/>
            <xsl:variable name="page" as="xs:integer"><xsl:call-template name="page-number"/></xsl:variable>
            <pagenum page="normal" id="pagenum_{$page}"><xsl:value-of select="$page"/></pagenum>
            <xsl:apply-templates select="node()" mode="add-pages-if-not-present"/>
        </xsl:copy>
    </xsl:template>

    <!-- A page number at every $sPerPage-th sentence of the current page (outside headings and
         the frontmatter doctitle), inserted before that sentence -->
    <xsl:template match="sent[@id][not(ancestor::*[self::h1 or self::h2 or self::h3 or self::h4 or self::h5 or self::h6 or self::doctitle[parent::frontmatter]])]" mode="add-pages-if-not-present">
        <xsl:if test="avh:relative-sent-index(.) mod $sPerPage = 0">
            <xsl:variable name="page" as="xs:integer"><xsl:call-template name="page-number"/></xsl:variable>
            <pagenum page="normal" id="pagenum_{$page}"><xsl:value-of select="$page"/></pagenum>
        </xsl:if>
        <xsl:copy>
            <xsl:apply-templates select="@*|node()" mode="add-pages-if-not-present"/>
        </xsl:copy>
    </xsl:template>

    <xsl:template match="@*|node()" mode="add-pages-if-not-present">
        <xsl:copy>
            <xsl:apply-templates select="@*|node()" mode="add-pages-if-not-present"/>
        </xsl:copy>
    </xsl:template>

</xsl:stylesheet>
