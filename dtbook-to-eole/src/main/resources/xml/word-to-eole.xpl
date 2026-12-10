<?xml version="1.0" encoding="UTF-8"?>
<p:declare-step xmlns:p="http://www.w3.org/ns/xproc" version="1.0"
                xmlns:px="http://www.daisy.org/ns/pipeline/xproc"
                xmlns:pxi="http://www.daisy.org/ns/pipeline/xproc/internal"
                xmlns:pf="http://www.daisy.org/ns/pipeline/functions"
                xmlns:c="http://www.w3.org/ns/xproc-step"
                xmlns:cx="http://xmlcalabash.com/ns/extensions"
                xmlns:xs="http://www.w3.org/2001/XMLSchema"
                type="px:word-to-eole.script" name="main"
                px:input-filesets="docx"
                px:output-filesets="files">

	<p:documentation xmlns="http://www.w3.org/1999/xhtml">
		<h1 px:role="name">Word to EOLE</h1>
		<p px:role="desc" xml:space="preserve">Convertir un fichier Word (.docx) en fichiers de distribution par la bibliotheque Eole de l'AVH (via une conversion intermediaire en DTBook)</p>
		<dl px:role="author">
			<dt>Name:</dt>
			<dd px:role="name">Nicolas Pavie</dd>
			<dt>E-mail:</dt>
			<dd><a px:role="contact" href="mailto:pavie.nicolas@gmail.com">pavie.nicolas@gmail.com</a></dd>
			<dt>Organisation:</dt>
			<dd px:role="organization">DAISY Consortium</dd>
		</dl>
	</p:documentation>

	<p:option name="source" required="true" px:type="anyFileURI" px:media-type="application/vnd.openxmlformats-officedocument.wordprocessingml.document">
		<p:documentation>
			<h2 px:role="name">Input Word file</h2>
			<p px:role="desc" xml:space="preserve">The Word (.docx) document you want to convert to Eole files</p>
		</p:documentation>
	</p:option>
	<p:option name="result" required="true" px:output="result" px:type="anyDirURI">
		<p:documentation>
			<h2 px:role="name">Files output</h2>
			<p px:role="desc" xml:space="preserve">Output folder of the conversion of the Word document</p>
		</p:documentation>
	</p:option>
	<p:option name="temp-dir" required="true" px:output="temp" px:type="anyDirURI">
		<!-- directory used for temporary files -->
	</p:option>

	<!-- ******************************************************************* -->
	<!-- Options forwarded to the word-to-dtbook script (../word-to-dtbook)   -->
	<!-- ******************************************************************* -->

	<p:option name="title" select="''" required="false" px:reusable="false">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Document title</h2>
		</p:documentation>
	</p:option>
	<p:option name="creator" select="''" required="false" px:reusable="false">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Document author</h2>
		</p:documentation>
	</p:option>
	<p:option name="publisher" select="''" cx:as="xs:string">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Document publisher</h2>
			<p px:role="desc">Publisher metadata (dc:Publisher) to be added</p>
		</p:documentation>
	</p:option>
	<p:option name="uid" select="''" required="false" px:reusable="false">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Document identifier</h2>
		</p:documentation>
	</p:option>
	<p:option name="subject" select="''" required="false" px:reusable="false">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Subject(s)</h2>
		</p:documentation>
	</p:option>
	<p:option name="accept-revisions" select="false()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Accept revisions</h2>
			<p px:role="desc">If the document has revisions that are not accepted, consider them as accepted for the conversion.</p>
		</p:documentation>
	</p:option>
	<p:option name="version" select="'14'" px:hidden="true"/>
	<p:option name="MasterSub" px:hidden="true" select="false()" cx:as="xs:boolean"/>
	<p:option name="pagination" select="'custom'">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Pagination mode</h2>
			<p px:role="desc">Define how page numbers are computed and inserted in the result</p>
		</p:documentation>
	</p:option>
	<p:option name="image-size" select="'original'">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Image resizing</h2>
		</p:documentation>
	</p:option>
	<p:option name="dpi" select="96" cx:as="xs:integer">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Image resampling value</h2>
			<p px:role="desc">Image resampling targeted resolution in dpi (dot-per-inch)</p>
		</p:documentation>
	</p:option>
	<p:option name="character-styles" select="false()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Translate character styles</h2>
		</p:documentation>
	</p:option>
	<p:option name="footnotes-position" select="'end'">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Footnotes position</h2>
		</p:documentation>
	</p:option>
	<p:option name="footnotes-level" select="0" cx:as="xs:integer">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Footnotes insertion level</h2>
		</p:documentation>
	</p:option>
	<p:option name="footnotes-numbering" cx:as="xs:string" select="'none'">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Footnotes numbering</h2>
		</p:documentation>
	</p:option>
	<p:option name="footnotes-start-value" cx:as="xs:integer" select="1" px:reusable="false">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Footnotes starting value</h2>
		</p:documentation>
	</p:option>
	<p:option name="footnotes-numbering-prefix" select="''">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Footnotes number prefix</h2>
		</p:documentation>
	</p:option>
	<p:option name="footnotes-numbering-suffix" select="''">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Footnotes number suffix</h2>
		</p:documentation>
	</p:option>
	<p:option name="disableDateGeneration" cx:as="xs:boolean" select="false()" px:hidden="true"/>
	<p:option name="disableGeneratorGeneration" cx:as="xs:boolean" select="false()" px:hidden="true"/>
	<p:option name="extract-shapes" cx:as="xs:boolean" select="false()" px:hidden="true"/>

	<!-- ******************************************************************* -->
	<!-- DTBook cleanup options, forwarded to both scripts                    -->
	<!-- ******************************************************************* -->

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
	<p:option name="simplifyHeadingLayout" select="false()" cx:as="xs:boolean" px:hidden="true"/>
	<p:option name="externalizeWhitespace" select="false()" cx:as="xs:boolean" px:hidden="true"/>
	<p:option name="documentLanguage" select="''" px:hidden="true">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Document language</h2>
			<p px:role="desc">Set or change the document main language</p>
		</p:documentation>
	</p:option>
	<p:option name="narrator" select="false()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Cleanup the document for audio synthesis</h2>
		</p:documentation>
	</p:option>
	<p:option name="ApplySentenceDetection" select="false()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Apply sentences detection</h2>
		</p:documentation>
	</p:option>
	<p:option name="WithDoctype" select="true()" cx:as="xs:boolean" px:hidden="true"/>

	<!-- ******************************************************************* -->
	<!-- Options forwarded to the dtbook-to-eole script (this module)        -->
	<!-- ******************************************************************* -->

	<p:option name="braille" select="true()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Créer les fichiers brailles</h2>
			<p px:role="desc">Génère les 4 fichiers brf pour la médiathèque</p>
		</p:documentation>
	</p:option>

	<p:option name="mention-audio" select="'Acapela Group'" cx:as="xs:string">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Fournisseur de voix pour l'audio</h2>
			<p px:role="desc">
				Ajoute le fournisseur de voix audio au document pour la préparation audio.
				Par défaut, ajoute 'Acapela Group'
			</p>
		</p:documentation>
	</p:option>

	<p:import href="http://www.daisy.org/pipeline/modules/word-to-dtbook/word-to-dtbook.xpl">
		<p:documentation>
			px:word-to-dtbook.script
		</p:documentation>
	</p:import>
	<p:import href="dtbook-to-eole.xpl">
		<p:documentation>
			px:dtbook-to-eole.script
		</p:documentation>
	</p:import>

	<p:variable name="dtbook-dir" select="concat($temp-dir,'word-to-dtbook/dtbook/')"/>

	<!-- ******************************************************************* -->
	<!-- STEP 1: Word (.docx) -> DTBook, with the word-to-dtbook script       -->
	<!-- ******************************************************************* -->

	<px:word-to-dtbook.script name="word-to-dtbook" px:message="Converting the Word document to DTBook" px:progress="1/2">
		<p:with-option name="source" select="$source"/>
		<p:with-option name="result" select="$dtbook-dir"/>
		<p:with-option name="title" select="$title"/>
		<p:with-option name="creator" select="$creator"/>
		<p:with-option name="publisher" select="$publisher"/>
		<p:with-option name="uid" select="$uid"/>
		<p:with-option name="subject" select="$subject"/>
		<p:with-option name="accept-revisions" select="$accept-revisions"/>
		<p:with-option name="version" select="$version"/>
		<p:with-option name="MasterSub" select="$MasterSub"/>
		<p:with-option name="pagination" select="$pagination"/>
		<p:with-option name="image-size" select="$image-size"/>
		<p:with-option name="dpi" select="$dpi"/>
		<p:with-option name="character-styles" select="$character-styles"/>
		<p:with-option name="footnotes-position" select="$footnotes-position"/>
		<p:with-option name="footnotes-level" select="$footnotes-level"/>
		<p:with-option name="footnotes-numbering" select="$footnotes-numbering"/>
		<p:with-option name="footnotes-start-value" select="$footnotes-start-value"/>
		<p:with-option name="footnotes-numbering-prefix" select="$footnotes-numbering-prefix"/>
		<p:with-option name="footnotes-numbering-suffix" select="$footnotes-numbering-suffix"/>
		<p:with-option name="disableDateGeneration" select="$disableDateGeneration"/>
		<p:with-option name="disableGeneratorGeneration" select="$disableGeneratorGeneration"/>
		<p:with-option name="extract-shapes" select="$extract-shapes"/>
		<p:with-option name="repair" select="$repair"/>
		<p:with-option name="tidy" select="$tidy"/>
		<p:with-option name="simplifyHeadingLayout" select="$simplifyHeadingLayout"/>
		<p:with-option name="externalizeWhitespace" select="$externalizeWhitespace"/>
		<p:with-option name="language" select="$documentLanguage"/>
		<p:with-option name="narrator" select="$narrator"/>
		<p:with-option name="ApplySentenceDetection" select="$ApplySentenceDetection"/>
		<p:with-option name="WithDoctype" select="$WithDoctype"/>
		<p:with-option name="temp-dir" select="concat($temp-dir,'word-to-dtbook/temp/')"/>
	</px:word-to-dtbook.script>

	<!-- Load the DTBook file(s) produced by the word-to-dtbook script -->
	<p:group name="load-dtbooks">
		<p:output port="result" sequence="true"/>
		<p:directory-list name="dtbook-list">
			<p:with-option name="path" select="$dtbook-dir"/>
		</p:directory-list>
		<p:for-each px:message="Loading the produced DTBook file(s)">
			<p:iteration-source select="//c:file[ends-with(@name,'.xml')]">
				<p:pipe step="dtbook-list" port="result"/>
			</p:iteration-source>
			<p:load>
				<p:with-option name="href" select="concat($dtbook-dir,@name)"/>
			</p:load>
		</p:for-each>
	</p:group>

	<!-- ******************************************************************* -->
	<!-- STEP 2: DTBook -> EOLE files, with the dtbook-to-eole script         -->
	<!-- ******************************************************************* -->

	<px:dtbook-to-eole.script name="dtbook-to-eole" px:message="Converting the DTBook to Eole files" px:progress="2/2">
		<p:input port="source">
			<p:pipe step="load-dtbooks" port="result"/>
		</p:input>
		<p:with-option name="result" select="$result"/>
		<p:with-option name="temp-dir" select="concat($temp-dir,'dtbook-to-eole/')"/>
		<p:with-option name="braille" select="$braille"/>
		<p:with-option name="mention-audio" select="$mention-audio"/>
		<p:with-option name="documentLanguage" select="$documentLanguage"/>
		<p:with-option name="publisher" select="$publisher"/>
	</px:dtbook-to-eole.script>

</p:declare-step>
