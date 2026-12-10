<xsl:stylesheet version="2.0"
    xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
    xmlns="http://www.daisy.org/z3986/2005/dtbook/"
    xpath-default-namespace="http://www.daisy.org/z3986/2005/dtbook/">
    <!-- The DTBook namespace is the DEFAULT namespace of this stylesheet (not a "dtb:" prefix)
         so that the injected elements are created prefix-less and serialized like the rest of the
         document; xpath-default-namespace makes the unprefixed names in patterns/selects match
         the DTBook namespace -->

    <xsl:template match="/">
        <xsl:copy>
            <xsl:apply-templates select="@*|node()"/>
        </xsl:copy>
    </xsl:template>

    <!-- mention par défaut : Acapela Group. -->
    <xsl:param name="mention-audio" select="'Acapela Group'"/>

    <!-- Add audio mention at the end of mentions_avh -->
    <xsl:template match="level1[@id='mentions_avh']">
        <xsl:copy>
            <xsl:apply-templates select="@*|node()"/>
            <p id="mentions_audio">
                    <sent id="legals_audio_1">Ce livre vous est lu par les voix de <xsl:value-of select="$mention-audio"/>.</sent>
            </p>
        </xsl:copy>
    </xsl:template>

    <!-- Delete former audio mentions if found -->
    <xsl:template match="p[@id='mentions_audio']" />

    <xsl:template match="@*|node()">
        <xsl:copy>
            <xsl:apply-templates select="@*|node()"/>
        </xsl:copy>
    </xsl:template>

    
    <!-- Generation d'identifiant unique pour les niveaux de titres (doctitle et part_{n}) -->
    <xsl:template match="frontmatter/doctitle">
        <xsl:copy>
            <xsl:apply-templates select="@*"/>
            <xsl:if test="not(@id)">
                <xsl:attribute name="id">doctitle</xsl:attribute>
            </xsl:if>
            <xsl:apply-templates select="node()"/>
        </xsl:copy>
    </xsl:template>
    <xsl:template match="h1|h2|h3|h4|h5|h6">
        <xsl:copy>
            <xsl:apply-templates select="@*"/>
            <xsl:if test="not(@id)">
                <xsl:attribute name="id"><xsl:value-of select="concat('part_', count(preceding::h1|preceding::h2|preceding::h3|preceding::h4|preceding::h5|preceding::h6) + 1)"/></xsl:attribute>
            </xsl:if>
            <xsl:apply-templates select="node()"/>
        </xsl:copy>
    </xsl:template>
    <xsl:template match="noteref">
        <xsl:copy>
            <xsl:apply-templates select="@*"/>
            <xsl:text>(Voir note </xsl:text>
            <xsl:apply-templates select="node()"/>
            <xsl:text>)</xsl:text>
        </xsl:copy>
    </xsl:template>
    <xsl:template match="note">
        <xsl:copy>
            <xsl:apply-templates select="@*"/>
            <p>Note <xsl:value-of select="//noteref[@idref=concat('#', current()/@id)][1]/text()"/> :</p>
            <xsl:apply-templates select="node()"/>
        </xsl:copy>
    </xsl:template>

</xsl:stylesheet>
