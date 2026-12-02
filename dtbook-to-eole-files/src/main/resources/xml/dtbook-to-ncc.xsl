<?xml version="1.0" encoding="UTF-8"?>
<!-- XSL de calcul d'un "faux" ncc : génère un fichier html de renvoi vers le contenu html lui même
    Ce fichier sera ensuite utilisé avec les smils produits par le synthétiseur du dtbook en utilisant les id pour refaire le lien.
    dans l'idée : 
    - On a d'un coté le html et son faux ncc avec les niveaux de titre identifié communs aux 2
    - Pour chaque fichier smil, pour chaque entrée "text"

  -->
<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
                xmlns:xs="http://www.w3.org/2001/XMLSchema"
                xmlns="http://www.w3.org/1999/xhtml"
                xpath-default-namespace="http://www.w3.org/1999/xhtml"
                xmlns:dtb="http://www.daisy.org/z3986/2005/dtbook/"
                exclude-result-prefixes="#all"
                version="2.0">

    <xsl:param name="mention-audio" select="'Acapela Group'"/>

                <!--  
    extrait d'un exemple 
<meta name="dc:identifier" content="FR-AVH-9782714313942-AUD" />
	<meta name="dc:title" content="La Maison du lac" />
	<meta name="dc:creator" content="Marius Loris Rodionoff" />
	<meta name="dc:language" content="fr" scheme="ISO 639" />
	<meta name="dc:date" content="2026-12-02" scheme="" />
	<meta name="dc:format" content="Daisy 2.02" />
	<meta name="dc:publisher" content="Corti" />
	<meta name="dc:description"
		content="Un jeune homme marche. On le suit, des vallées cévenoles au Morvan, à travers des paysages qui se découvrent sous ses pas comme autant de strates de temps. Il faut dire que Lev, spécialisé en archéologie médiévale, est en rupture. Il cherche quelque chose, peut-être un sens à sa vie, à son travail, à ses espoirs politiques et amoureux. Une maison cristallise sa quête et avec elle reflue un parfum d’enfance. Dans ses parages revivent des grands-parents, une histoire de l’émigration russe, un certain rapport au langage mais aussi à la table, savoureux et truculent. Marius Loris Rodionoff signe ici un premier roman charnel et organique, une odyssée en miniature tissée de l’étoffe des souvenirs, qui donne corps aux lieux et aux êtres, aux noms comme aux saveurs." />
	<meta name="dc:source" content="9782714313942" scheme="ISBN" />
	<meta name="ncc:setInfo" content="1 of 1" />
	<meta name="ncc:sourceDate" content="2026" />
	<meta name="ncc:generator" content="SCENARI 6.3.16 / paon 1.4.0" />
	<meta name="ncc:narrator" content="Manon, HQ 22k, French, Acapela-cloud TTS" />
	<meta name="ncc:multimediaType" content="audioFullText" />
	<meta name="ncc:charset" content="utf-8" />
	<meta name="ncc:files" content="53" />
	<meta name="ncc:totalTime" content="03:14:33.520" />
	<meta name="ncc:depth" content="1" />
	<meta name="ncc:tocItems" content="138" />
	<meta name="ncc:pageNormal" content="113" />
	<meta name="ncc:maxPageNormal" content="113" />
	<meta name="ncc:pageFront" content="0" />
	<meta name="ncc:pageSpecial" content="0" />
	<meta name="ncc:prodNotes" content="0" />
	<meta name="ncc:sidebars" content="0" />
	<meta name="ncc:footnotes" content="0" />
	<meta name="ncc:sourcePublisher" content="Corti" />
  -->

    <xsl:variable name="filename" select="tokenize(base-uri(.), '/')[last()]"/>
    <xsl:variable name="htmlfile" select="substring($filename, 1, string-length($filename) - 4) || '.html'"/>

    <xsl:template match="/">
        <html>
            <head>
                <meta http-equiv="Content-Type" content="text/html; charset=utf-8" />
                <title><xsl:value-of select="/dtb:dtbook/dtb:head/dtb:meta[@name='dc:Title']/@content"/></title>
                <xsl:apply-templates select="/dtb:dtbook/dtb:head/dtb:meta"/>
                <meta name="ncc:charset" content="utf-8" />
            </head>
            <xsl:apply-templates select="/dtb:dtbook/dtb:book"/>
        </html>
    </xsl:template>
    <xsl:template match="dtb:book">
        <body>
            <xsl:for-each select="dtb:frontmatter/dtb:doctitle | //dtb:h1 | //dtb:h2 | //dtb:h3 | //dtb:h4 | //dtb:h5 | //dtb:h6 | //dtb:pagenum">
                <xsl:apply-templates select="."/>
            </xsl:for-each>
        </body>
    </xsl:template>
    <xsl:template match="dtb:frontmatter/dtb:doctitle">
        <h1 class="title" id="{@id}">
            <a href="{$htmlfile}#{@id}">
                <xsl:apply-templates select=".//text()[not(ancestor::dtb:pagenum or ancestor::dtb:noteref)]"/>
            </a>
        </h1>
    </xsl:template>
    <xsl:template match="dtb:h1 | dtb:h2 | dtb:h3 | dtb:h4 | dtb:h5 | dtb:h6">
        <xsl:variable name="level" select="substring(local-name(), 2)"/>
        <xsl:element name="h{$level}" >
            <a href="{$htmlfile}#{@id}">
                <xsl:apply-templates select=".//text()[not(ancestor::dtb:pagenum or ancestor::dtb:noteref)]"/>
            </a>
        </xsl:element>
    </xsl:template>

    <xsl:template match="dtb:pagenum">
        <span class="page-{@page}" id="{@id}">
            <a href="{$htmlfile}#{@id}">
                <xsl:apply-templates select="text()"/>
            </a>
        </span>
    </xsl:template>


    <xsl:template match="dtb:meta">
        <xsl:choose>
            <xsl:when test="@name and @content and starts-with(@name, 'dc:')">
                <meta name="{lower-case(@name)}" content="{@content}"/>
            </xsl:when>
            <!-- Supprimer les meta d'accessibilité de l'epub -->
            <xsl:when test="starts-with(@name, 'schema:')"/>
            <xsl:when test="@name=('a11y:pageBreakSource', 'pageBreakSource')"/>
            <!-- Supprimer les meta spécific du dtbook -->
            <xsl:when test="starts-with(@name, 'schema:')"/>
            <xsl:when test="@name and @content">
                <meta name="{@name}" content="{@content}"/>
            </xsl:when>
            <xsl:otherwise>
                <xsl:copy>
                    <xsl:apply-templates select="@*|node()"/>
                </xsl:copy>
            </xsl:otherwise>
        </xsl:choose>
    </xsl:template>

    <xsl:template match="@*|node()">
        <xsl:copy>
            <xsl:apply-templates select="@*|node()"/>
        </xsl:copy>
    </xsl:template>


</xsl:stylesheet>
