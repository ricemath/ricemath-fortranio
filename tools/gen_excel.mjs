// Writes (or checks) excel/functions.json and excel/manifest.xml from excel/src/catalog.ts.
// Run: node tools/gen_excel.mjs --write | --check
import { readFileSync, writeFileSync } from 'node:fs';
import { catalog } from '../excel/src/catalog.ts';

const root = new URL('../excel/', import.meta.url);
const json = JSON.stringify({
  allowCustomDataForDataTypeAny: true,
  functions: catalog.map((e) => ({
    id: e.id,
    name: e.id,
    description: e.description,
    parameters: e.params.map((p) => ({
      name: p.name, description: p.description, type: p.type, dimensionality: p.dimensionality,
      ...(p.optional ? { optional: true } : {}),
    })),
    result: { dimensionality: e.result },
    options: { stream: false, cancelable: false },
  })),
}, null, 2) + '\n';

const manifest = `<?xml version="1.0" encoding="UTF-8"?>
<OfficeApp xmlns="http://schemas.microsoft.com/office/appforoffice/1.1"
           xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
           xmlns:bt="http://schemas.microsoft.com/office/officeappbasictypes/1.0"
           xmlns:ov="http://schemas.microsoft.com/office/taskpaneappversionoverrides"
           xsi:type="TaskPaneApp">
  <Id>5b1f6e1c-3c8a-4d0e-9a57-2f1c0d6a7e41</Id>
  <Version>0.1.0.0</Version>
  <ProviderName>ricemath</ProviderName>
  <DefaultLocale>en-US</DefaultLocale>
  <DisplayName DefaultValue="ricemath fortranio"/>
  <Description DefaultValue="Read and write the text of Fortran programs in Excel."/>
  <Hosts><Host Name="Workbook"/></Hosts>
  <DefaultSettings><SourceLocation DefaultValue="https://example.com/fortranio/taskpane.html"/></DefaultSettings>
  <Permissions>ReadWriteDocument</Permissions>
  <VersionOverrides xmlns="http://schemas.microsoft.com/office/taskpaneappversionoverrides" xsi:type="VersionOverridesV1_0">
    <Hosts>
      <Host xsi:type="Workbook">
        <AllFormFactors>
          <ExtensionPoint xsi:type="CustomFunctions">
            <Script><SourceLocation resid="Functions.Script.Url"/></Script>
            <Page><SourceLocation resid="Functions.Page.Url"/></Page>
            <Metadata><SourceLocation resid="Functions.Metadata.Url"/></Metadata>
            <Namespace resid="Functions.Namespace"/>
          </ExtensionPoint>
        </AllFormFactors>
      </Host>
    </Hosts>
    <Resources>
      <bt:Urls>
        <bt:Url id="Functions.Script.Url" DefaultValue="https://example.com/fortranio/functions.js"/>
        <bt:Url id="Functions.Metadata.Url" DefaultValue="https://example.com/fortranio/functions.json"/>
        <bt:Url id="Functions.Page.Url" DefaultValue="https://example.com/fortranio/functions.html"/>
      </bt:Urls>
      <bt:ShortStrings>
        <bt:String id="Functions.Namespace" DefaultValue="RICEMATH.FORTRANIO"/>
      </bt:ShortStrings>
    </Resources>
  </VersionOverrides>
</OfficeApp>
`;

const files = { 'functions.json': json, 'manifest.xml': manifest };
const mode = process.argv[2];
let bad = false;
for (const [name, want] of Object.entries(files)) {
  const url = new URL(name, root);
  if (mode === '--write') writeFileSync(url, want);
  else if (mode === '--check') {
    let have = '';
    try { have = readFileSync(url, 'utf8'); } catch { /* missing */ }
    if (have !== want) { console.error(`excel/${name} is out of date: run node tools/gen_excel.mjs --write`); bad = true; }
  } else { console.error('usage: gen_excel.mjs --write | --check'); process.exit(2); }
}
process.exit(bad ? 1 : 0);
