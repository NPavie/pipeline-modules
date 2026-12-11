<?xml version="1.0" encoding="UTF-8"?>
<p:declare-step xmlns:p="http://www.w3.org/ns/xproc" version="1.0"
                xmlns:px="http://www.daisy.org/ns/pipeline/xproc"
                xmlns:pxi="http://www.daisy.org/ns/pipeline/xproc/internal"
                xmlns:pf="http://www.daisy.org/ns/pipeline/functions"
                xmlns:c="http://www.w3.org/ns/xproc-step"
                xmlns:cx="http://xmlcalabash.com/ns/extensions"
                xmlns:xs="http://www.w3.org/2001/XMLSchema"
                xmlns:d="http://www.daisy.org/ns/pipeline/data"
                xmlns:dtb="http://www.daisy.org/z3986/2005/dtbook/"
                xmlns:map="http://www.w3.org/2005/xpath-functions/map"
				xmlns:pef="http://www.daisy.org/ns/2008/pef"
				xmlns:dc="http://purl.org/dc/elements/1.1/"
                type="px:dtbook-to-eole.script" name="main"
                px:input-filesets="dtbook"
                px:output-filesets="files">

	<p:documentation xmlns="http://www.w3.org/1999/xhtml">
		<h1 px:role="name">DTBook to EOLE</h1>
		<p px:role="desc" xml:space="preserve">Convertir un fichier DTBook en fichiers de distribution par la bibliotheque Eole de l'AVH</p>
		<dl px:role="author">
			<dt>Name:</dt>
			<dd px:role="name">Nicolas Pavie</dd>
			<dt>E-mail:</dt>
			<dd><a px:role="contact" href="mailto:pavie.nicolas@gmail.com">pavie.nicolas@gmail.com</a></dd>
			<dt>Organisation:</dt>
			<dd px:role="organization">DAISY Consortium</dd>
		</dl>
	</p:documentation>

	<p:input port="source" primary="true" px:media-type="application/x-dtbook+xml" sequence="true">
		<p:documentation>
			<h2 px:role="name">Input DTBook</h2>
			<p px:role="desc" xml:space="preserve">The DTBook document you want to convert to Eole files</p>
		</p:documentation>
	</p:input>
	<p:option name="result" required="true" px:output="result" px:type="anyDirURI">
		<p:documentation>
			<h2 px:role="name">Files output</h2>
			<p px:role="desc" xml:space="preserve">Output folder of the conversion of the DTBook XML</p>
		</p:documentation>
	</p:option>

	<!-- Générer les fichiers pour le braille -->
	<p:option name="braille" select="true()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Créer les fichiers brailles</h2>
			<p px:role="desc">Génère les 4 fichiers brf pour la médiathèque</p>
		</p:documentation>
	</p:option>

	<p:option name="audio" select="false()" cx:as="xs:boolean">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Créer les fichiers audio</h2>
			<p px:role="desc">Génère les fichiers audio pour la médiathèque (dossier Audio + version zip en M_filename.zip pour la médiathèque)</p>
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

	<p:option name="tts-provider" select="'acapela'" cx:as="xs:string">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Moteur de synthèse vocale (TTS)</h2>
			<p px:role="desc" xml:space="preserve">Moteur utilisé pour produire les fichiers audio : 'acapela' (défaut, serveur Acapela local, Linux uniquement)
			ou 'elevenlabs' (compte ElevenLabs ; nécessite les propriétés fr.asso.avh.pipeline.elevenlabs.key, fr.asso.avh.pipeline.elevenlabs.model et fr.asso.avh.pipeline.elevenlabs.voice)</p>
		</p:documentation>
	</p:option>

	<p:option name="documentLanguage" select="''" px:hidden="true">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Tidy - Document language</h2>
			<p px:role="desc">Set a document language</p>
		</p:documentation>
	</p:option>

	<p:option name="publisher" select="''" cx:as="xs:string">
		<p:documentation xmlns="http://www.w3.org/1999/xhtml">
			<h2 px:role="name">Narrator - Publisher</h2>
			<p px:role="desc" xml:space="preserve">Publisher to be added as dc:Publisher if none is defined in the dtbook</p>
		</p:documentation>
	</p:option>

	<p:option name="temp-dir" required="true" px:output="temp" px:type="anyDirURI">
		<!-- directory used for temporary files -->
	</p:option>

	<p:import href="http://www.daisy.org/pipeline/modules/common-utils/library.xpl">
		<p:documentation>
			px:error
			px:log-error
		</p:documentation>
	</p:import>
	<p:import href="http://www.daisy.org/pipeline/modules/fileset-utils/library.xpl">
		<p:documentation>
			px:fileset-add-entry
			px:fileset-copy
			px:fileset-filter
			px:fileset-from-dir
			px:fileset-store
		</p:documentation>
	</p:import>
	
	<p:import href="http://www.daisy.org/pipeline/modules/dtbook-utils/library.xpl">
		<p:documentation>
			px:dtbook-break-detect
			px:dtbook-unwrap-words
			px:dtbook-upgrade
			px:dtbook-load
		</p:documentation>
	</p:import>
	<p:import href="http://www.daisy.org/pipeline/modules/braille/dtbook-to-pef/library.xpl">
		<p:documentation>
			px:dtbook-to-pef
		</p:documentation>
	</p:import>
	<p:import href="http://www.daisy.org/pipeline/modules/dtbook-to-html/library.xpl">
		<p:documentation>
			px:dtbook-to-html
		</p:documentation>
	</p:import>
	<p:import href="http://www.daisy.org/pipeline/modules/html-utils/library.xpl">
		<p:documentation>
			px:html-downgrade
		</p:documentation>
	</p:import>
	<p:import href="http://www.daisy.org/pipeline/modules/dtbook-to-epub3/dtbook-to-epub3.xpl">
		<p:documentation>
			px:dtbook-to-epub3.script
		</p:documentation>
	</p:import>
	<p:import href="http://www.daisy.org/pipeline/modules/epub3-to-daisy202/epub3-to-daisy202.xpl">
		<p:documentation>
			px:epub3-to-daisy202.script
		</p:documentation>
	</p:import>
	<cx:import href="http://www.daisy.org/pipeline/modules/css-utils/library.xsl" type="application/xslt+xml">
		<p:documentation>
			pf:css-parse-medium
		</p:documentation>
	</cx:import>
	<cx:import href="http://www.daisy.org/pipeline/modules/braille/pef-utils/library.xsl" type="application/xslt+xml">
		<p:documentation>
			pf:pef-assert-embossable
		</p:documentation>
	</cx:import>
	<p:import href="http://www.daisy.org/pipeline/modules/braille/pef-utils/library.xpl">
        <p:documentation>
            px:pef-store
        </p:documentation>
    </p:import>
	
	<p:import href="http://www.daisy.org/pipeline/modules/braille/dtbook-to-pef/dtbook-to-pef.xpl">
		<p:documentation>
			px:dtbook-to-pef.script
		</p:documentation>
	</p:import>

	<p:import href="library.xpl">
		<p:documentation>
			px:dtbook-clean
		</p:documentation>
	</p:import>
	<p:import href="make-daisy2-avh.xpl">
		<p:documentation>
			px:make-daisy2-avh
		</p:documentation>
	</p:import>


	<p:variable name="repair" select="true()"/>
	<p:variable name="tidy" select="true()"/>
	<p:variable name="narrator" select="true()"/>
	<p:variable name="simplifyHeadingLayout" select="true()"/>
	<p:variable name="externalizeWhitespace" select="true()"/>
	<p:variable name="ApplySentenceDetection" select="true()"/>
	<p:variable name="WithDoctype" select="true()"/>

	<!-- ******************************************************************* -->
	<!-- DTBOOK CLEANUP: apply cleanup routines and optionally tag sentences -->
	<!-- ******************************************************************* -->

	<p:for-each px:message="Cleaning DTBook(s)" px:progess="1/2">
		<p:variable name="output-base" select="replace(replace(base-uri(.),'^.*/([^/]+)$','$1'),'\.[^\.]*$','')"/>
		<p:variable name="output-name" select="concat($output-base,'.xml')"/>

		<p:identity name="current-doc"/>

		<!-- Clean the DTBook (legal mentions added, no audio mention yet): used for the PEF outputs -->
		<px:dtbook-clean name="cleaned">
			<p:input port="source">
				<p:pipe step="current-doc" port="result"/>
			</p:input>
			<p:with-option name="repair" select="$repair"/>
			<p:with-option name="tidy" select="$tidy"/>
			<p:with-option name="simplifyHeadingLayout" select="$simplifyHeadingLayout"/>
			<p:with-option name="externalizeWhitespace" select="$externalizeWhitespace"/>
			<p:with-option name="documentLanguage" select="$documentLanguage"/>
			<p:with-option name="narrator" select="false()"/>
			<p:with-option name="publisher" select="$publisher"/>
			<p:with-option name="ApplySentenceDetection" select="false()"/>
			<p:with-option name="WithDoctype" select="false()"/>
			<p:with-option name="prepare-audio" select="false()"/>
		</px:dtbook-clean>

		<!-- <p:store name="store-text" px:message="Storing the updated DTBook ...">
			<p:input port="source">
				<p:pipe step="cleaned" port="result"/>
			</p:input>
			<p:with-option name="href" select="concat(resolve-uri($result),$output-base,'-text.xml')"/>
		</p:store> -->
		<!-- Fileset + in-memory view of the cleaned DTBook, for the PEF outputs -->
		<px:fileset-add-entry media-type="application/x-dtbook+xml" name="dtbook">
			<p:input port="source.fileset">
				<p:inline exclude-inline-prefixes="#all"><d:fileset/></p:inline>
			</p:input>
			<p:input port="entry">
				<p:pipe step="cleaned" port="result"/>
			</p:input>
		</px:fileset-add-entry>
		<px:dtbook-load name="load">
			<!-- <p:input port="source.fileset">
				<p:pipe step="dtbook" port="result.fileset"/>
			</p:input> -->
			<p:input port="source.in-memory">
				<p:pipe step="dtbook" port="result.in-memory"/>
			</p:input>
		</px:dtbook-load>
		<p:choose name="braille">
			<p:when test="$braille">
				<!-- 
					"transform": "(translator:liblouis)(formatter:dotify)",
					"stylesheet-parameters": "(hyphenation:\"auto\", line-spacing:\"single\", maximum-number-of-sheets:1000, allow-volume-break-inside-leaf-section-factor:0, prefer-volume-break-before-higher-level-factor:0, notes-placement:\"end-of-book\")",
					"duplex": `false`,
					"page-width": `${30}`,
					"page-height": `${28}`,
					"braille-code": `(liblouis-table:\"${tables.abr_fr}\")`
			 	-->
				<p:variable name="braille-abr-fr" select="'(liblouis-table:&quot;fr-bfu-g2.ctb&quot;)'"/>
				<p:variable name="braille-int-fr" select="'(liblouis-table:&quot;fr-bfu-comp6.utb&quot;)'"/>
				<p:variable name="page-width" select="'30'"/>
				<p:variable name="page-height" select="'28'"/>
				<p:variable name="duplex" select="'false'"/>
				<p:variable name="saddle-stitch" select="'false'"/>
				<p:variable name="allow-text-overflow-trimming" select="'false'"/>	
				<p:variable name="hyphenation-at-page-breaks" select="'true'"/>	
				<p:variable name="stylesheet-parameters"
					select="concat(
						'(hyphenation: &quot;manual&quot;, ',
						'line-spacing: &quot;single&quot;, ',
						'maximum-number-of-sheets: &quot;1000&quot;, ',
						'allow-volume-break-inside-leaf-section-factor: &quot;10&quot;, ',
						'prefer-volume-break-before-higher-level-factor: &quot;0&quot;, ',
						'notes-placement: &quot;end-of-book&quot;)'
					)"/>
				<p:variable name="medium"
                    select="pf:pef-assert-embossable(
                              pf:css-parse-medium((
                                'embossed AND (-daisy-format:pef)',
                                map:merge((
                                  map:entry('device-width',$page-width),
                                  map:entry('device-height',$page-height),
                                  map:entry('duplex',$duplex),
                                  map:entry('saddle-stitch',$saddle-stitch),
                                  map:entry('-daisy-document-locale',(/*/@xml:lang,'und')[1]))))))">
						<p:pipe step="main" port="source"/>
					</p:variable>
				<p:try name="try-pef-int" px:message="Producing the NUM_INT files (uncontracted braille)">
					<p:group name="generate-int">
						<p:output port="result" primary="true" sequence="true"/>
						<px:dtbook-to-pef name="convert-pef-int" px:message="Transforming from DTBook to PEF" px:progress="92/98">
							<p:input port="source.in-memory">
								<p:pipe step="load" port="result.in-memory"/>
							</p:input>
							<p:with-option name="temp-dir" select="concat($temp-dir,'PEF_INT/')"/>
							<p:with-option name="stylesheet" select="''" xmlns:_="embossed"/>
							<p:with-option name="parameters" select="($stylesheet-parameters,
																	map:merge((
																		map:entry('page-width',$page-width),
																		map:entry('page-height',$page-height),
																		map:entry('duplex',$duplex),
																		map:entry('saddle-stitch',$saddle-stitch),
																		map:entry('hyphenation-at-page-breaks',$hyphenation-at-page-breaks),
																		map:entry('allow-text-overflow-trimming',$allow-text-overflow-trimming),
																		map:entry('preview-table',''))))"/>
							<p:with-option name="transform"
										select="concat($braille-int-fr,'(translator:liblouis)(formatter:dotify)')"/>
							<p:with-option name="medium" select="$medium"/>
							<p:with-option name="include-obfl" select="'false'"/>
						</px:dtbook-to-pef>
						<p:xslt name="brf-int-us" px:message="Converting the NUM_INT PEF to US BRF (US ASCII braille)">
							<p:input port="source">
								<p:pipe step="convert-pef-int" port="result"/>
							</p:input>
							<p:input port="stylesheet">
								<p:document href="pef-to-brf.xsl"/>
							</p:input>
							<p:with-param name="target-code" select="'us'"/>
						</p:xslt>
						<p:store name="store-num-int-us" px:message="Storing the NUM_INT US BRF file" method="text" encoding="UTF-8">
							<p:input port="source">
								<p:pipe step="brf-int-us" port="result"/>
							</p:input>
							<p:with-option name="href" select="concat(resolve-uri($result),$output-base,'_NUM_INT_US.brf')"/>
						</p:store>
						<p:xslt name="brf-int-fr" px:message="Converting the NUM_INT PEF to FR BRF (French braille)">
							<p:input port="source">
								<p:pipe step="convert-pef-int" port="result"/>
							</p:input>
							<p:input port="stylesheet">
								<p:document href="pef-to-brf.xsl"/>
							</p:input>
							<p:with-param name="target-code" select="'fr'"/>
						</p:xslt>
						<p:store name="store-num-int-fr" px:message="Storing the NUM_INT FR BRF file" method="text" encoding="windows-1252">
							<p:input port="source">
								<p:pipe step="brf-int-fr" port="result"/>
							</p:input>
							<p:with-option name="href" select="concat(resolve-uri($result),$output-base,'_NUM_INT_FR.brf')"/>
						</p:store>
						<p:identity name="pef-int-result">
							<p:input port="source">
								<p:pipe step="convert-pef-int" port="result"/>
							</p:input>
						</p:identity>
					</p:group>
					<p:catch name="catch-int">
						<p:output port="result" primary="true" sequence="true"/>
						<p:identity name="catch-int-result">
							<p:input port="source">
								<p:empty/>
							</p:input>
						</p:identity>
						<px:message severity="ERROR">
							<p:input port="error">
								<p:pipe step="catch-int" port="error"/>
							</p:input>
						</px:message>
						<p:identity px:message="Failed to produce the NUM_INT PEF file, continuing with the remaining steps" px:message-severity="WARN"/>
					</p:catch>
				</p:try>
				<p:sink/>
				<p:try name="try-pef-abr" px:message="Producing the NUM_ABR files (uncontracted braille)">
					<p:group name="generate-abr">
						<p:output port="result" primary="true" sequence="true"/>
						<px:dtbook-to-pef name="convert-pef-abr" px:message="Transforming from DTBook to PEF" px:progress="92/98">
							<p:input port="source.fileset">
								<p:pipe step="load" port="result.fileset"/>
							</p:input>
							<p:input port="source.in-memory">
								<p:pipe step="load" port="result.in-memory"/>
							</p:input>
							<p:with-option name="temp-dir" select="concat($temp-dir,'PEF_INT/')"/>
							<p:with-option name="stylesheet" select="''" xmlns:_="embossed"/>
							<p:with-option name="parameters" select="($stylesheet-parameters,
																	map:merge((
																		map:entry('page-width',$page-width),
																		map:entry('page-height',$page-height),
																		map:entry('duplex',$duplex),
																		map:entry('saddle-stitch',$saddle-stitch),
																		map:entry('hyphenation-at-page-breaks',$hyphenation-at-page-breaks),
																		map:entry('allow-text-overflow-trimming',$allow-text-overflow-trimming),
																		map:entry('preview-table',''))))"/>
							<p:with-option name="transform"
										select="concat($braille-abr-fr,'(translator:liblouis)(formatter:dotify)')"/>
							<p:with-option name="medium" select="$medium"/>
							<p:with-option name="include-obfl" select="'false'"/>
						</px:dtbook-to-pef>
						<p:xslt name="brf-abr-us" px:message="Converting the NUM_ABR PEF to US BRF (US ASCII braille)">
							<p:input port="source">
								<p:pipe step="convert-pef-abr" port="result"/>
							</p:input>
							<p:input port="stylesheet">
								<p:document href="pef-to-brf.xsl"/>
							</p:input>
							<p:with-param name="target-code" select="'us'"/>
						</p:xslt>
						<p:store name="store-num-abr-us" px:message="Storing the NUM_ABR US BRF file" method="text" encoding="UTF-8">
							<p:input port="source">
								<p:pipe step="brf-abr-us" port="result"/>
							</p:input>
							<p:with-option name="href" select="concat(resolve-uri($result),$output-base,'_NUM_ABR_US.brf')"/>
						</p:store>
						<p:xslt name="brf-abr-fr" px:message="Converting the NUM_ABR PEF to FR BRF (French braille)">
							<p:input port="source">
								<p:pipe step="convert-pef-abr" port="result"/>
							</p:input>
							<p:input port="stylesheet">
								<p:document href="pef-to-brf.xsl"/>
							</p:input>
							<p:with-param name="target-code" select="'fr'"/>
						</p:xslt>
						<p:store name="store-num-abr-fr" px:message="Storing the NUM_ABR FR BRF file" method="text" encoding="windows-1252">
							<p:input port="source">
								<p:pipe step="brf-abr-fr" port="result"/>
							</p:input>
							<p:with-option name="href" select="concat(resolve-uri($result),$output-base,'_NUM_ABR_FR.brf')"/>
						</p:store>
						<p:identity name="pef-abr-result">
							<p:input port="source">
								<p:pipe step="convert-pef-abr" port="result"/>
							</p:input>
						</p:identity>
					</p:group>
					<p:catch name="catch-abr">
						<p:output port="result" primary="true" sequence="true"/>
						<p:identity name="catch-abr-result">
							<p:input port="source">
								<p:empty/>
							</p:input>
						</p:identity>
						<px:message severity="ERROR">
							<p:input port="error">
								<p:pipe step="catch-abr" port="error"/>
							</p:input>
						</px:message>
						<p:identity px:message="Failed to produce the NUM_ABR PEF file, continuing with the remaining steps" px:message-severity="WARN"/>
					</p:catch>
				</p:try>
				<p:sink/>
			</p:when>
			<p:otherwise>
				<p:sink/>
			</p:otherwise>
		</p:choose>

		<!-- Copying dtbook side resources (from the parsed input document, so that the resources are discovered) -->
		<px:fileset-add-entry media-type="application/x-dtbook+xml" name="dtbook-res">
			<p:input port="source.fileset">
				<p:inline exclude-inline-prefixes="#all"><d:fileset/></p:inline>
			</p:input>
			<p:input port="entry">
				<p:pipe step="current-doc" port="result"/>
			</p:input>
		</px:fileset-add-entry>
		<px:dtbook-load name="load-res">
			<p:input port="source.fileset">
				<p:pipe step="dtbook-res" port="result.fileset"/>
			</p:input>
			<p:input port="source.in-memory">
				<p:pipe step="dtbook-res" port="result.in-memory"/>
			</p:input>
		</px:dtbook-load>
		<px:fileset-filter not-media-types="application/x-dtbook+xml"/>
		<px:fileset-copy name="copy">
			<p:with-option name="target" select="resolve-uri($result)"/>
		</px:fileset-copy>
		<px:fileset-store>
			<p:input port="in-memory.in">
				<p:pipe step="copy" port="result.in-memory"/>
			</p:input>
		</px:fileset-store>
		
		<!-- Clean again with the audio mention added: used for the DTBook, XHTML5 and HTML4 outputs -->
		<px:dtbook-clean name="cleaned-audio">
			<p:input port="source">
				<p:pipe step="current-doc" port="result"/>
			</p:input>
			<p:with-option name="repair" select="$repair"/>
			<p:with-option name="tidy" select="$tidy"/>
			<p:with-option name="simplifyHeadingLayout" select="$simplifyHeadingLayout"/>
			<p:with-option name="externalizeWhitespace" select="$externalizeWhitespace"/>
			<p:with-option name="documentLanguage" select="$documentLanguage"/>
			<p:with-option name="narrator" select="$narrator"/>
			<p:with-option name="publisher" select="$publisher"/>
			<p:with-option name="ApplySentenceDetection" select="$ApplySentenceDetection"/>
			<p:with-option name="WithDoctype" select="$WithDoctype"/>
			<p:with-option name="prepare-audio" select="true()"/>
			<p:with-option name="mention-audio" select="$mention-audio"/>
			<p:with-option name="add-pages" select="true()"/>
		</px:dtbook-clean>

		<p:store name="store-final" px:message="Storing the updated DTBook ...">
			<p:input port="source">
				<p:pipe step="cleaned-audio" port="result"/>
			</p:input>
			<p:with-option name="href" select="concat(resolve-uri($result),$output-name)"/>
		</p:store>

		<!-- Reload the stored DTBook as a parsed document, for the HTML outputs -->
		<p:load name="reload-final" cx:depends-on="store-final">
			<p:with-option name="href" select="concat(resolve-uri($result),$output-name)"/>
		</p:load>

		<!-- Fileset + in-memory view of the stored DTBook (with the audio mention), for the HTML outputs -->
		<px:fileset-add-entry media-type="application/x-dtbook+xml" name="dtbook-final">
			<p:input port="source.fileset">
				<p:inline exclude-inline-prefixes="#all"><d:fileset/></p:inline>
			</p:input>
			<p:input port="entry">
				<p:pipe step="reload-final" port="result"/>
			</p:input>
		</px:fileset-add-entry>
		<px:dtbook-load name="load-final">
			<p:input port="source.fileset">
				<p:pipe step="dtbook-final" port="result.fileset"/>
			</p:input>
			<p:input port="source.in-memory">
				<p:pipe step="dtbook-final" port="result.in-memory"/>
			</p:input>
		</px:dtbook-load>

		<!-- XHTML5 output, produced similarly to the dtbook-to-html script -->
		<px:dtbook-to-html name="to-xhtml" px:message="Converting the DTBook to XHTML5">
			<p:input port="source.fileset">
				<p:pipe step="load-final" port="result.fileset"/>
			</p:input>
			<p:input port="source.in-memory">
				<p:pipe step="load-final" port="result.in-memory"/>
			</p:input>
			<p:with-option name="filename" select="$output-base"/>
			<p:with-option name="output-dir" select="resolve-uri($result)"/>
			<p:with-option name="temp-dir" select="concat($temp-dir,'dtbook-to-html/')"/>
			<p:with-option name="validation" select="'off'"/>
		</px:dtbook-to-html>
		<!-- Normalize the heading levels of the XHTML5 file (the dtbook-to-html export starts at
		     h3): each heading gets the rank of its nearest ancestor heading + 1, top-level headings
		     become h1 -->
		<p:xslt name="normalize-headings" px:message="Normalizing the heading levels of the XHTML5 file">
			<p:input port="source">
				<p:pipe step="to-xhtml" port="result.in-memory"/>
			</p:input>
			<p:input port="stylesheet">
				<p:document href="normalize-heading-levels.xsl"/>
			</p:input>
			<p:input port="parameters">
				<p:empty/>
			</p:input>
		</p:xslt>
		<!-- Extract the DTBook metadata (head/meta) and copy it back into the HTML4 file head:
		     the meta tag definition is the same in DTBook and HTML4 -->
		<p:filter name="dtbook-metas" select="/dtb:dtbook/dtb:head/dtb:meta" px:message="Extracting the DTBook metadata">
			<p:input port="source">
				<p:pipe step="reload-final" port="result"/>
			</p:input>
		</p:filter>
		<p:insert name="xhtml-with-metas" match="/*:html/*:head" position="last-child" px:message="Copying the DTBook metadata back into the XHTML5 head">
			<p:input port="source">
				<p:pipe step="normalize-headings" port="result"/>
			</p:input>
			<p:input port="insertion">
				<p:pipe step="dtbook-metas" port="result"/>
			</p:input>
		</p:insert>
		<!-- Rebuild the inserted meta elements in the namespace of the HTML document, dropping the
		     namespace declarations inherited from the DTBook (e.g. xmlns:mml) -->
		<p:xslt name="xhtml-final" px:message="Moving the copied DTBook metadata to the XHTML namespace">
			<p:input port="source">
				<p:pipe step="xhtml-with-metas" port="result"/>
			</p:input>
			<p:input port="stylesheet">
				<p:inline exclude-inline-prefixes="#all">
					<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="2.0"
					                xmlns="http://www.w3.org/1999/xhtml"
					                xpath-default-namespace="http://www.w3.org/1999/xhtml"
					                exclude-result-prefixes="#all">
						<xsl:template match="@*|node()">
							<xsl:copy copy-namespaces="no">
								<xsl:apply-templates select="@*|node()"/>
							</xsl:copy>
						</xsl:template>
						<xsl:template match="head/*:meta[namespace-uri()='http://www.daisy.org/z3986/2005/dtbook/']">
							<meta>
								<xsl:copy-of select="@*"/>
							</meta>
						</xsl:template>
					</xsl:stylesheet>
				</p:inline>
			</p:input>
			<p:input port="parameters">
				<p:empty/>
			</p:input>
		</p:xslt>
		
		<!-- <p:identity name="xhtml-final">
			<p:input port="source">
				<p:pipe step="normalize-headings" port="result"/>
			</p:input>
		</p:identity> -->

		<!-- Store only the XHTML5 document (not the intermediary ZedAI files) -->
		<px:fileset-filter name="xhtml-only" media-types="application/xhtml+xml">
			<p:input port="source">
				<p:pipe step="to-xhtml" port="result.fileset"/>
			</p:input>
		</px:fileset-filter>
		<px:fileset-store name="store-xhtml" px:message="Storing the XHTML5 file">
			<p:input port="fileset.in">
				<p:pipe step="xhtml-only" port="result"/>
			</p:input>
			<p:input port="in-memory.in">
				<p:pipe step="xhtml-final" port="result"/>
			</p:input>
		</px:fileset-store>

		<!-- Reload the stored XHTML5 as a parsed document -->
		<p:load name="reload-xhtml" cx:depends-on="store-xhtml">
			<p:with-option name="href" select="concat(resolve-uri($result),$output-base,'.xhtml')"/>
		</p:load>

		<!-- HTML4 output from the XHTML5, using px:html-downgrade from html-utils -->
		<px:html-downgrade name="to-html4" px:message="Downgrading the XHTML5 file to HTML4">
			<p:input port="source">
				<p:pipe step="reload-xhtml" port="result"/>
			</p:input>
		</px:html-downgrade>
		<!-- Normalize the heading levels of the XHTML5 file (the dtbook-to-html export starts at
		     h3): each heading gets the rank of its nearest ancestor heading + 1, top-level headings
		     become h1 -->
		<p:xslt name="normalize-headings-html" px:message="Normalizing the heading levels of the XHTML5 file">
			<p:input port="source">
				<p:pipe step="to-html4" port="result"/>
			</p:input>
			<p:input port="stylesheet">
				<p:document href="normalize-heading-levels.xsl"/>
			</p:input>
			<p:input port="parameters">
				<p:empty/>
			</p:input>
		</p:xslt>
		<!-- TODO : générer un ncc.html à partir du html4 -->

		<p:identity name="html-final">
			<p:input port="source">
				<p:pipe step="normalize-headings-html" port="result"/>
			</p:input>
		</p:identity>
		
		<p:store px:message="Storing the HTML4 file">
			<p:input port="source">
				<p:pipe step="html-final" port="result"/>
			</p:input>
			<p:with-option name="href" select="concat(resolve-uri($result),$output-base,'.html')"/>
		</p:store>


		<!-- Audio output (dossier Audio(smil+mp3+ncc) + zip M_<base>.zip), produit après le HTML4 avec l'outil synthesize -->
		<p:choose name="audio-choice">
			<p:when test="$audio">
				<px:make-daisy2-avh name="make-daisy2-avh" px:message="Producing the audio files (Audio folder and M_ zip)">
					<p:with-option name="dtbook" select="concat(resolve-uri($result),$output-name)"/>
					<p:with-option name="html" select="concat(resolve-uri($result),$output-base,'.html')"/>
					<p:with-option name="tts-provider" select="$tts-provider"/>
					<p:with-option name="output-dir" select="resolve-uri($result)"/>
					<p:with-option name="temp-dir" select="concat($temp-dir,'make-daisy2-avh/')"/>
				</px:make-daisy2-avh>
			</p:when>
			<p:otherwise>
				<p:identity>
					<p:input port="source"><p:empty/></p:input>
				</p:identity>
			</p:otherwise>
		</p:choose>

		<p:sink name="the-end">
			<p:input port="source">
				<p:pipe step="html-final" port="result"/>
				<!-- <p:pipe step="generate-ncc" port="result"/> -->
			</p:input>
		</p:sink>

		<!-- traitement en epub3 (pour mediaoverlay) et daisy2.02 texte pre-synthese  annulé
		   - le traitement coté pipeline s'avère assez couteux en temps supplémentaire
		     Pour le moment, mon idée serait de générés le dtbook prêt pour synthèse audio (envoyé a mon programme de synthèse dtbook vers smil1+audio+ncc.html)
		     Puis dans le smil 1 remplacer le lien xml dtbook vers le html correspondant
			 Puis génération du ncc.html à partir des smils et du contenu html
			 (récupérer les titres + les pages)
		 -->
		<!-- EPUB3 output, produced with the dtbook-to-epub3 script from the stored DTBook (with the audio
		     mention). The script names the EPUB after the DTBook base name: ${base}.epub in the output folder.
		     An error must not stop the remaining steps -->
		<!-- <p:try name="try-epub" px:message="Producing the EPUB3 file">
			<p:group>
				<p:output port="result" primary="true" sequence="true"/>
				<px:dtbook-to-epub3.script name="to-epub">
					<p:input port="source">
						<p:pipe step="reload-final" port="result"/>
					</p:input>
					<p:with-option name="result" select="resolve-uri($result)"/>
					<p:with-option name="temp-dir" select="concat($temp-dir,'dtbook-to-epub3/')"/>
					<p:with-option name="validation" select="'off'"/>
					<p:with-option name="audio" select="'false'"/>
				</px:dtbook-to-epub3.script>
				<p:identity name="epub-done">
					<p:input port="source">
						<p:pipe step="to-epub" port="status"/>
					</p:input>
				</p:identity>
			</p:group>
			<p:catch name="catch-epub">
				<p:output port="result" primary="true" sequence="true"/>
				<p:identity name="catch-epub-result">
					<p:input port="source">
						<p:empty/>
					</p:input>
				</p:identity>
				<px:message severity="ERROR">
					<p:input port="error">
						<p:pipe step="catch-epub" port="error"/>
					</p:input>
				</px:message>
				<p:identity px:message="Failed to produce the EPUB3 file, continuing with the remaining steps" px:message-severity="WARN"/>
			</p:catch>
		</p:try> -->

		<!-- DAISY 2.02 output, produced with the epub3-to-daisy202 script from the EPUB3 file. The script
		     stores the DAISY 2.02 file-set in a subfolder of its result folder named after the EPUB
		     dc:identifier; that subfolder is copied to ${base}_daisy202 in the output folder.
		     An error must not stop the remaining steps -->
		<!-- <p:try name="try-daisy202" px:message="Producing the DAISY 2.02 file-set">
			<p:group>
				<p:output port="result" primary="true" sequence="true"/>
				<p:variable name="daisy202-temp" select="concat($temp-dir,'daisy202/')"/>
				<px:epub3-to-daisy202.script name="to-daisy202" cx:depends-on="try-epub">
					<p:with-option name="source" select="concat(resolve-uri($result),$output-base,'.epub')"/>
					<p:with-option name="result" select="$daisy202-temp"/>
					<p:with-option name="temp-dir" select="concat($temp-dir,'epub3-to-daisy202/')"/>
					<p:with-option name="validation" select="'off'"/>
				</px:epub3-to-daisy202.script>
				<p:identity name="daisy202-done">
					<p:input port="source">
						<p:pipe step="to-daisy202" port="validation-status"/>
					</p:input>
				</p:identity>
				<p:directory-list name="daisy202-list" cx:depends-on="daisy202-done">
					<p:with-option name="path" select="$daisy202-temp"/>
				</p:directory-list>
				<px:fileset-from-dir name="daisy202-fileset">
					<p:with-option name="path" select="concat($daisy202-temp,(//c:directory/c:directory)[1]/@name,'/')">
						<p:pipe step="daisy202-list" port="result"/>
					</p:with-option>
				</px:fileset-from-dir>
				<px:fileset-copy name="move-daisy202">
					<p:input port="source.fileset">
						<p:pipe step="daisy202-fileset" port="result"/>
					</p:input>
					<p:with-option name="target" select="concat(resolve-uri($result),$output-base,'_daisy202/')"/>
				</px:fileset-copy>
				<px:fileset-store name="store-daisy202" px:message="Storing the DAISY 2.02 file-set in the output folder">
					<p:input port="fileset.in">
						<p:pipe step="move-daisy202" port="result.fileset"/>
					</p:input>
					<p:input port="in-memory.in">
						<p:pipe step="move-daisy202" port="result.in-memory"/>
					</p:input>
				</px:fileset-store>
				<p:identity name="daisy202-result">
					<p:input port="source">
						<p:pipe step="daisy202-done" port="result"/>
					</p:input>
				</p:identity>
			</p:group>
			<p:catch name="catch-daisy202">
				<p:output port="result" primary="true" sequence="true"/>
				<p:identity name="catch-daisy202-result">
					<p:input port="source">
						<p:empty/>
					</p:input>
				</p:identity>
				<px:message severity="ERROR">
					<p:input port="error">
						<p:pipe step="catch-daisy202" port="error"/>
					</p:input>
				</px:message>
				<p:identity px:message="Failed to produce the DAISY 2.02 file-set, continuing with the remaining steps" px:message-severity="WARN"/>
			</p:catch>
		</p:try> -->

		
	</p:for-each>

</p:declare-step>
