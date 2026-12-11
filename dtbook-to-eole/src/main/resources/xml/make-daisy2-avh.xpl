<?xml version="1.0" encoding="UTF-8"?>
<p:declare-step xmlns:p="http://www.w3.org/ns/xproc" version="1.0"
                xmlns:px="http://www.daisy.org/ns/pipeline/xproc"
                xmlns:c="http://www.w3.org/ns/xproc-step"
                xmlns:cx="http://xmlcalabash.com/ns/extensions"
                xmlns:xs="http://www.w3.org/2001/XMLSchema"
                type="px:make-daisy2-avh" name="main">

	<p:documentation xmlns="http://www.w3.org/1999/xhtml">
		<h1 px:role="name">Make DAISY 2.02 AVH audio files</h1>
		<p px:role="desc" xml:space="preserve">Synthesize a DTBook document with the bundled "synthesize" tool (local Acapela server or ElevenLabs account)
		and produce, in the output directory, an "Audio" subfolder with the mp3/smil files and the html file, plus a "M_&lt;html&gt;.zip" archive of that folder for the médiathèque.</p>
	</p:documentation>

	<p:output port="result" primary="true">
		<p:pipe step="make-zip" port="result"/>
	</p:output>

	<p:option name="dtbook" required="true" px:type="anyFileURI">
		<p:documentation>
			<h2 px:role="name">DTBook file</h2>
			<p px:role="desc">The DTBook file to synthesize</p>
		</p:documentation>
	</p:option>
	<p:option name="html" required="true" px:type="anyFileURI">
		<p:documentation>
			<h2 px:role="name">HTML file</h2>
			<p px:role="desc">The HTML4 file associated to the DTBook (copied into the Audio folder, and used to name the zip archive)</p>
		</p:documentation>
	</p:option>
	<p:option name="tts-provider" select="'acapela'" cx:as="xs:string">
		<p:documentation>
			<h2 px:role="name">TTS provider</h2>
			<p px:role="desc" xml:space="preserve">Voice provider used for the synthesis: "acapela" (default, requires a Linux system with a local Acapela server)
			or "elevenlabs" (requires the fr.asso.avh.pipeline.elevenlabs.key/model/voice properties)</p>
		</p:documentation>
	</p:option>
	<p:option name="output-dir" required="true" px:type="anyDirURI">
		<p:documentation>
			<h2 px:role="name">Output directory</h2>
			<p px:role="desc">Directory receiving the "Audio" subfolder and the "M_&lt;html&gt;.zip" archive</p>
		</p:documentation>
	</p:option>
	<p:option name="temp-dir" required="true" px:type="anyDirURI">
		<p:documentation>
			<h2 px:role="name">Temporary directory</h2>
			<p px:role="desc">Directory used to unpack the synthesize tool and as synthesis working directory</p>
		</p:documentation>
	</p:option>

	<p:import href="http://www.daisy.org/pipeline/modules/common-utils/library.xpl">
		<p:documentation>
			px:error
			px:message
		</p:documentation>
	</p:import>
	<p:import href="http://www.daisy.org/pipeline/modules/file-utils/library.xpl">
		<p:documentation>
			px:copy
			px:info
			px:mkdir
			px:move
		</p:documentation>
	</p:import>
	<p:import href="http://www.daisy.org/pipeline/modules/zip-utils/library.xpl">
		<p:documentation>
			px:zip
		</p:documentation>
	</p:import>

	<!-- ******************************************************************* -->
	<!-- Checks: provider value, OS (acapela is Linux-only), elevenlabs      -->
	<!-- properties                                                          -->
	<!-- ******************************************************************* -->

	<p:variable name="provider" select="lower-case(normalize-space($tts-provider))"/>
	<p:choose name="provider-check">
		<p:when test="$provider=('acapela','elevenlabs')">
			<p:identity>
				<p:input port="source"><p:empty/></p:input>
			</p:identity>
		</p:when>
		<p:otherwise>
			<px:error code="AVH01" message="Invalid tts-provider '$1': must be 'acapela' or 'elevenlabs'">
				<p:with-option name="param1" select="$tts-provider"/>
			</px:error>
		</p:otherwise>
	</p:choose>
	<p:sink>
		<p:input port="source">
			<p:pipe step="provider-check" port="result"/>
		</p:input>
	</p:sink>

	<p:variable name="os-name" select="p:system-property('os.name')"/>
	<p:variable name="is-windows" select="starts-with(lower-case($os-name),'windows')"/>
	<p:variable name="is-linux" select="starts-with(lower-case($os-name),'linux')"/>
	<p:choose name="os-check">
		<p:when test="$provider='acapela' and not($is-linux)">
			<px:error code="AVH02" message="The 'acapela' tts-provider requires a Linux system with a local Acapela server (current OS: $1)">
				<p:with-option name="param1" select="$os-name"/>
			</px:error>
		</p:when>
		<p:otherwise>
			<p:identity>
				<p:input port="source"><p:empty/></p:input>
			</p:identity>
		</p:otherwise>
	</p:choose>
	<p:sink>
		<p:input port="source">
			<p:pipe step="os-check" port="result"/>
		</p:input>
	</p:sink>

	<!-- ElevenLabs credentials, loaded from the pipeline properties and bound as
	     environment variables for the synthesize process (written as a .env file in
	     its working directory, which the tool loads before reading the process env) -->
	<p:variable name="el-key" select="normalize-space(p:system-property('fr.asso.avh.pipeline.elevenlabs.key'))"/>
	<p:variable name="el-model" select="normalize-space(p:system-property('fr.asso.avh.pipeline.elevenlabs.model'))"/>
	<p:variable name="el-voice" select="normalize-space(p:system-property('fr.asso.avh.pipeline.elevenlabs.voice'))"/>
	<p:choose name="elevenlabs-check">
		<p:when test="$provider='elevenlabs' and ($el-key='' or $el-model='' or $el-voice='')">
			<px:error code="AVH03" message="Missing ElevenLabs configuration for the 'elevenlabs' tts-provider: set the properties fr.asso.avh.pipeline.elevenlabs.key, fr.asso.avh.pipeline.elevenlabs.model and fr.asso.avh.pipeline.elevenlabs.voice (key set: $1, model set: $2, voice set: $3)">
				<p:with-option name="param1" select="if ($el-key='') then 'no' else 'yes'"/>
				<p:with-option name="param2" select="if ($el-model='') then 'no' else 'yes'"/>
				<p:with-option name="param3" select="if ($el-voice='') then 'no' else 'yes'"/>
			</px:error>
		</p:when>
		<p:otherwise>
			<p:identity>
				<p:input port="source"><p:empty/></p:input>
			</p:identity>
		</p:otherwise>
	</p:choose>
	<p:sink>
		<p:input port="source">
			<p:pipe step="elevenlabs-check" port="result"/>
		</p:input>
	</p:sink>

	<!-- ******************************************************************* -->
	<!-- Paths                                                               -->
	<!-- ******************************************************************* -->

	<p:variable name="platform" select="if ($is-windows) then 'win-x64' else 'linux-x64'"/>
	<p:variable name="exe-name" select="if ($is-windows) then 'synthesize.exe' else 'synthesize'"/>
	<p:variable name="tool-dir" select="concat($temp-dir,'synthesize-tool/')"/>
	<p:variable name="exe-href" select="concat($tool-dir,$exe-name)"/>
	<!-- resource of the bundled tool, relative to this pipeline (resolved inside the module jar) -->
	<p:variable name="exe-resource" select="concat('exe/',$platform,'/',$exe-name)"/>
	<p:variable name="exe-path" select="if ($is-windows) then replace($exe-href,'^file:///','') else replace($exe-href,'^file://','')"/>
	<p:variable name="synth-dir" select="concat($temp-dir,'synthesize-output/')"/>
	<p:variable name="synth-dir-path" select="if ($is-windows) then replace($synth-dir,'^file:///','') else replace($synth-dir,'^file://','')"/>
	<p:variable name="dtbook-name" select="replace($dtbook,'^.*/([^/]+)$','$1')"/>
	<p:variable name="dtbook-path" select="if ($is-windows) then replace($dtbook,'^file:///','') else replace($dtbook,'^file://','')"/>
	<p:variable name="html-name" select="replace($html,'^.*/([^/]+)$','$1')"/>
	<p:variable name="audio-dir" select="concat($output-dir,'Audio/')"/>
	<p:variable name="zip-name" select="concat('M_',replace($html-name,'\.html$',''),'.zip')"/>
	<p:variable name="synth-args" select="if ($provider='elevenlabs')
	                                      then concat('--elevenlabs --smil --for-html ',$dtbook-path,' ',$synth-dir-path)
	                                      else concat('--smil --for-html ',$dtbook-path,' ',$synth-dir-path)"/>

	<!-- ******************************************************************* -->
	<!-- Unpack the synthesize tool from the module resources (if not        -->
	<!-- already done)                                                       -->
	<!-- ******************************************************************* -->

	<px:mkdir name="mkdir-tool">
		<p:with-option name="href" select="$tool-dir"/>
	</px:mkdir>
	<p:sink/>
	<px:info name="exe-info">
		<p:with-option name="href" select="$exe-href"/>
	</px:info>
	<p:choose name="unpack" cx:depends-on="mkdir-tool">
		<p:when test="empty(/*)">
			<p:load name="load-exe">
				<p:with-option name="href" select="$exe-resource"/>
				<p:with-option name="content-type" select="'application/octet-stream'"/>
			</p:load>
			<p:store name="store-exe" content-type="application/octet-stream" encoding="base64" px:message="Unpacking the synthesize tool">
				<p:input port="source">
					<p:pipe step="load-exe" port="result"/>
				</p:input>
				<p:with-option name="href" select="$exe-href"/>
			</p:store>
		</p:when>
		<p:otherwise>
			<p:identity>
				<p:input port="source">
					<p:pipe step="exe-info" port="result"/>
				</p:input>
			</p:identity>
		</p:otherwise>
	</p:choose>
	<p:sink>
		<p:input port="source">
			<p:pipe step="unpack" port="result"/>
		</p:input>
	</p:sink>

	<!-- on Linux the unpacked binary needs the executable bit -->
	<p:choose name="chmod" cx:depends-on="unpack">
		<p:when test="$is-linux">
			<p:exec name="chmod-exe">
				<p:input port="source"><p:empty/></p:input>
				<p:with-option name="command" select="'chmod'"/>
				<p:with-option name="args" select="concat('+x ',$exe-path)"/>
				<p:with-option name="failure-threshold" select="0"/>
			</p:exec>
			<p:sink/>
		</p:when>
		<p:otherwise>
			<p:identity>
				<p:input port="source"><p:empty/></p:input>
			</p:identity>
		</p:otherwise>
	</p:choose>
	<p:sink>
		<p:input port="source">
			<p:pipe step="chmod" port="result"/>
		</p:input>
	</p:sink>

	<!-- ******************************************************************* -->
	<!-- Synthesis working directory (+ .env with the ElevenLabs credentials) -->
	<!-- ******************************************************************* -->

	<px:mkdir name="mkdir-synth">
		<p:with-option name="href" select="$synth-dir"/>
	</px:mkdir>
	<p:sink/>
	<p:choose name="write-env" cx:depends-on="mkdir-synth">
		<p:when test="$provider='elevenlabs'">
			<p:template name="env-content">
				<p:input port="template">
					<p:inline><env>ELEVENLABS_KEY={$key}&#xA;ELEVENLABS_MODEL={$model}&#xA;ELEVENLABS_VOICE={$voice}&#xA;</env></p:inline>
				</p:input>
				<p:input port="parameters"><p:empty/></p:input>
				<p:with-param name="key" select="$el-key"/>
				<p:with-param name="model" select="$el-model"/>
				<p:with-param name="voice" select="$el-voice"/>
			</p:template>
			<p:store name="store-env" method="text" encoding="UTF-8" omit-xml-declaration="true">
				<p:input port="source">
					<p:pipe step="env-content" port="result"/>
				</p:input>
				<p:with-option name="href" select="concat($synth-dir,'.env')"/>
			</p:store>
		</p:when>
		<p:otherwise>
			<p:identity>
				<p:input port="source"><p:empty/></p:input>
			</p:identity>
		</p:otherwise>
	</p:choose>
	<p:sink>
		<p:input port="source">
			<p:pipe step="write-env" port="result"/>
		</p:input>
	</p:sink>

	<!-- ******************************************************************* -->
	<!-- Run the synthesis (any error is raised)                             -->
	<!-- ******************************************************************* -->

	<p:try name="try-synthesize" cx:depends-on="chmod write-env" px:message="Synthesizing the DTBook with the synthesize tool">
		<p:group>
			<p:output port="result" primary="true"/>
			<p:exec name="run-synthesize">
				<p:input port="source"><p:empty/></p:input>
				<p:with-option name="command" select="$exe-path"/>
				<p:with-option name="args" select="$synth-args"/>
				<p:with-option name="cwd" select="$synth-dir-path"/>
				<p:with-option name="failure-threshold" select="0"/>
				<p:with-option name="show-stderr" select="'true'"/>
			</p:exec>
			<px:message name="log-synth-output" severity="INFO">
				<p:input port="source">
					<p:pipe step="run-synthesize" port="result"/>
				</p:input>
			</px:message>
			<p:identity name="synth-result">
				<p:input port="source">
					<p:pipe step="log-synth-output" port="result"/>
				</p:input>
			</p:identity>
		</p:group>
		<p:catch name="catch-synthesize">
			<p:output port="result" primary="true"/>
			<px:error code="AVH04">
				<p:input port="error">
					<p:pipe step="catch-synthesize" port="error"/>
				</p:input>
			</px:error>
		</p:catch>
	</p:try>
	<p:sink>
		<p:input port="source">
			<p:pipe step="try-synthesize" port="result"/>
		</p:input>
	</p:sink>

	<!-- ******************************************************************* -->
	<!-- Move the synthesized files (except the DTBook copy) to the Audio    -->
	<!-- folder, and copy the html file into it                              -->
	<!-- ******************************************************************* -->

	<px:mkdir name="mkdir-audio">
		<p:with-option name="href" select="$audio-dir"/>
	</px:mkdir>
	<p:sink/>
	<p:directory-list name="synth-list" cx:depends-on="try-synthesize">
		<p:with-option name="path" select="$synth-dir"/>
	</p:directory-list>
	<p:for-each name="move-synth-outputs" cx:depends-on="mkdir-audio">
		<p:iteration-source select="//c:file[not(@name=$dtbook-name)]">
			<p:pipe step="synth-list" port="result"/>
		</p:iteration-source>
		<px:move>
			<p:with-option name="href" select="concat($synth-dir,@name)"/>
			<p:with-option name="target" select="concat($audio-dir,@name)"/>
		</px:move>
	</p:for-each>
	<p:sink>
		<p:input port="source">
			<p:pipe step="move-synth-outputs" port="result"/>
		</p:input>
	</p:sink>
	<px:copy name="copy-html" cx:depends-on="mkdir-audio">
		<p:with-option name="href" select="$html"/>
		<p:with-option name="target" select="concat($audio-dir,$html-name)"/>
	</px:copy>
	<p:sink/>

	<!-- ******************************************************************* -->
	<!-- Zip the Audio folder as M_<html>.zip in the output directory        -->
	<!-- ******************************************************************* -->

	<p:directory-list name="audio-list" cx:depends-on="move-synth-outputs copy-html">
		<p:with-option name="path" select="$audio-dir"/>
	</p:directory-list>
	<p:xslt name="zip-manifest">
		<p:input port="source">
			<p:pipe step="audio-list" port="result"/>
		</p:input>
		<p:input port="stylesheet">
			<p:inline exclude-inline-prefixes="#all">
				<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="2.0"
				                xmlns:c="http://www.w3.org/ns/xproc-step">
					<xsl:param name="audio-dir" select="''"/>
					<xsl:output method="xml" indent="no"/>
					<xsl:template match="/">
						<c:zip-manifest>
							<xsl:for-each select="//c:file">
								<c:entry name="{@name}" href="{concat($audio-dir,@name)}"/>
							</xsl:for-each>
						</c:zip-manifest>
					</xsl:template>
				</xsl:stylesheet>
			</p:inline>
		</p:input>
		<p:input port="parameters"><p:empty/></p:input>
		<p:with-param name="audio-dir" select="$audio-dir"/>
	</p:xslt>
	<p:for-each name="load-audio-files">
		<p:iteration-source select="//c:file">
			<p:pipe step="audio-list" port="result"/>
		</p:iteration-source>
		<p:output port="result" sequence="true"/>
		<p:load>
			<p:with-option name="href" select="concat($audio-dir,@name)"/>
			<p:with-option name="content-type" select="'application/octet-stream'"/>
		</p:load>
	</p:for-each>
	<px:zip name="make-zip" px:message="Creating the M_ archive of the Audio folder">
		<p:input port="source">
			<p:pipe step="load-audio-files" port="result"/>
		</p:input>
		<p:input port="manifest">
			<p:pipe step="zip-manifest" port="result"/>
		</p:input>
		<p:with-option name="href" select="concat($output-dir,$zip-name)"/>
	</px:zip>

</p:declare-step>
