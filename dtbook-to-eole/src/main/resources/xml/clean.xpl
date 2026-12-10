<?xml version="1.0" encoding="UTF-8"?>
<p:declare-step
    xmlns:p="http://www.w3.org/ns/xproc" version="1.0"
    xmlns:px="http://www.daisy.org/ns/pipeline/xproc"
    xmlns:pxi="http://www.daisy.org/ns/pipeline/xproc/internal"
    xmlns:cx="http://xmlcalabash.com/ns/extensions"
    xmlns:xs="http://www.w3.org/2001/XMLSchema"
	xmlns:dtb="http://www.daisy.org/z3986/2005/dtbook/"
    type="px:dtbook-clean" name="main">
    <p:input port="source" px:media-type="application/x-dtbook+xml" sequence="false" primary="true">
        <p:documentation xmlns="http://www.w3.org/1999/xhtml">
            <p>A single DTBook document</p>
        </p:documentation>
    </p:input>
    <p:output port="result" primary="true">
		<p:pipe step="cleaned" port="result"/>
	</p:output>
	<!-- testing with dtbook-load port forwarding -->
	<!-- <p:output port="result.fileset" primary="true">
        <p:pipe step="load" port="result.fileset"/>
    </p:output>
    <p:output port="result.in-memory" sequence="true">
        <p:pipe step="load" port="result.in-memory"/>
    </p:output> -->

    <p:option name="repair" select="false()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Repair the DTBook</h2>
			<p px:role="desc" xml:space="preserve">Apply repair routines on the DTBook.</p>
		</p:documentation>
	</p:option>
	<p:option name="tidy" select="false()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Tidy up the DTBook</h2>
			<p px:role="desc" xml:space="preserve">Apply tidying routines on the DTBook.</p>
		</p:documentation>
	</p:option>
	<p:option name="simplifyHeadingLayout" select="false()" cx:as="xs:boolean" px:hidden="true">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Tidy - Simplify headings layout</h2>
			<p px:role="desc" xml:space="preserve">Simplify the level structure

   Redundant level structure is sometimes used to mimic the original layout, but can pose a problem in
   some circumstances. By selecting this option the script simplifies the level structure by removing
   redundant levels (subordinate levels will be moved upwards). Note that the headings of the affected
   levels will also change, which will alter the appearance of the layout.</p>
		</p:documentation>
	</p:option>
	<p:option name="externalizeWhitespace" select="false()" cx:as="xs:boolean" px:hidden="true">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Tidy - Externalize whitespaces</h2>
			<p px:role="desc" xml:space="preserve">Externalize leading and trailing whitespace

   from em, strong, sub, sup, pagenum, noteref.</p>
		</p:documentation>
	</p:option>
	<p:option name="documentLanguage" select="''" px:hidden="true">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Tidy - Document language</h2>
			<p px:role="desc">Set a document language</p>
		</p:documentation>
	</p:option>
	<p:option name="narrator" select="false()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Cleanup the document for audio synthesis</h2>
			<p px:role="desc" xml:space="preserve">Apply cleaning routines on the document to prepare it for text-to-speech processes.</p>
		</p:documentation>
	</p:option>
	<p:option name="publisher" select="''" cx:as="xs:string">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Narrator - Publisher</h2>
			<p px:role="desc" xml:space="preserve">Publisher to be added as dc:Publisher if none is defined in the dtbook</p>
		</p:documentation>
	</p:option>
	<p:option name="ApplySentenceDetection" select="false()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Apply sentences detection</h2>
			<p px:role="desc">Encapsulate sentences within the document</p>
		</p:documentation>
	</p:option>
	<p:option name="prepare-audio" select="false()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Prepare the dtbook for audio</h2>
			<p px:role="desc" xml:space="preserve">Add the AVH audio mention (avh/prepare-audio.xsl) to the document and add required ids on first doctitle and headings.</p>
		</p:documentation>
	</p:option>
	<p:option name="mention-audio" select="'Acapela Group'" cx:as="xs:string">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Fournisseur de voix</h2>
			<p px:role="desc" xml:space="preserve">Ajoute la mention audio AVH au document. Par défaut, ajoute 'Acapela Group.'</p>
		</p:documentation>
	</p:option>
	<p:option name="add-pages" select="false()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Add the page numbers</h2>
			<p px:role="desc" xml:space="preserve">Add the AVH page numbers (avh/add-pages.xsl) to the document.</p>
		</p:documentation>
	</p:option>
	
	<p:option name="WithDoctype" select="true()" cx:as="xs:boolean" px:hidden="true">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Include doctype in resulting DTBook(s)</h2>
			<p px:role="desc" xml:space="preserve">Include doctype in resulting DTBook(s)

   The resulting DTBook will have a standard DTBook 2005-3 doctype, optionally with MathML declaration
   if MathML is present in the document.</p>
		</p:documentation>
	</p:option>

	<!-- <p:option name="temp" required="true" px:type="anyDirURI">
		<p:documentation>
			<h2 px:role="name">DTBook temporary output</h2>
			<p px:role="desc" xml:space="preserve">Output folder of the conversion to DTBook XML (needed for xml reserialization)</p>
		</p:documentation>
	</p:option> -->

	<!-- <p:import href="http://www.daisy.org/pipeline/modules/fileset-utils/library.xpl">
		<p:documentation>
			px:fileset-add-entry
			px:fileset-copy
			px:fileset-filter
			px:fileset-store
		</p:documentation>
	</p:import> -->
	<p:import href="http://www.daisy.org/pipeline/modules/dtbook-utils/library.xpl">
		<p:documentation>
			px:dtbook-break-detect
			px:dtbook-unwrap-words
			px:dtbook-upgrade
			px:dtbook-load
		</p:documentation>
	</p:import>
	<p:import href="fix-dtbook/fix-dtbook.xpl">
		<p:documentation>
			pxi:dtbook-fix
		</p:documentation>
	</p:import>
	<p:import href="fix-dtbook/doctyping.xpl">
		<p:documentation>
			pxi:dtbook-doctyping
		</p:documentation>
	</p:import>
	<!-- <p:variable name="output-name" select="concat(replace(replace(base-uri(.),'^.*/([^/]+)$','$1'),'\.[^\.]*$',''),'.xml')"/> -->
	<p:group name="cleaned">
	    <p:output port="result"/>
        <px:dtbook-upgrade/>
    	<!-- Apply routines -->
    	<pxi:dtbook-fix>
    		<p:with-option name="repair" select="$repair"/>
    		<p:with-option name="tidy" select="$tidy"/>
    		<p:with-option name="simplifyHeadingLayout" select="$simplifyHeadingLayout"/>
    		<p:with-option name="externalizeWhitespace" select="$externalizeWhitespace"/>
    		<p:with-option name="documentLanguage" select="$documentLanguage"/>
    		<p:with-option name="narrator" select="$narrator"/>
    		<p:with-option name="publisher" select="$publisher"/>
    	</pxi:dtbook-fix>
		<!-- add mentions legales -->
		<p:xslt name="add-mentions-legales">
			<p:input port="stylesheet"><p:document href="avh/mentions-legales.xsl"/></p:input>
			<p:input port="parameters"><p:empty/></p:input>
		</p:xslt>
		<!-- add mentions audio -->
		<p:choose>
			<p:when test="$prepare-audio">
				<p:xslt name="prepare-dtbook-for-audio">
					<p:input port="stylesheet"><p:document href="avh/prepare-audio.xsl"/></p:input>
					<p:with-param name="mention-audio" select="$mention-audio"/>
				</p:xslt>
			</p:when>
			<p:otherwise>
				<p:identity/>
			</p:otherwise>
		</p:choose>
    	<p:choose>
    		<p:when test="$ApplySentenceDetection">
    			<px:dtbook-break-detect/>
    			<px:dtbook-unwrap-words/>
    		</p:when>
    		<p:otherwise>
    			<p:identity/>
    		</p:otherwise>
    	</p:choose>
		
		<p:choose>
			<p:when test="$add-pages"> 
				<p:xslt name="add-pages-if-not-present">
					<p:input port="stylesheet"><p:document href="avh/add-pages-if-not-present.xsl"/></p:input>
					<p:input port="parameters"><p:empty/></p:input>
				</p:xslt>
			</p:when>
			<p:otherwise>
				<p:identity/>
			</p:otherwise>
		</p:choose>
    	<p:choose>
    		<p:when test="$WithDoctype">
    			<!-- DTBook with doctype (result is serialized) -->
    			<!--
    			    FIXME: this should be handled with px:fileset-store
    			-->
    			<pxi:dtbook-doctyping/>
    		</p:when>
    		<p:otherwise>
    			<p:identity/>
    		</p:otherwise>
    	</p:choose>
	</p:group>
	
	<!-- The result is a plain text file due to cleaning process injecting xml tags as raw text
	  so the following steps are needed to store it correctly on disk before re-reading it -->
	<!-- 
	<px:fileset-add-entry media-type="application/x-dtbook+xml" name="dtbook">
		<p:input port="entry">
			<p:pipe step="cleaned" port="result"/>
		</p:input>
	</px:fileset-add-entry>
	<px:dtbook-load name="load" />
	<px:fileset-filter not-media-types="application/x-dtbook+xml"/>
	<px:fileset-copy name="copy">
		<p:with-option name="target" select="resolve-uri($temp)"/>
	</px:fileset-copy>
	<px:fileset-store>
		<p:input port="in-memory.in">
			<p:pipe step="copy" port="result.in-memory"/>
		</p:input>
	</px:fileset-store> -->
	
</p:declare-step>
