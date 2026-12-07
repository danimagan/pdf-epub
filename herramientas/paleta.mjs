// Genera la paleta Material 3 de la app (ui/material/ui/styling/material_palette.slint) y los colores de
// estado (ui/tema.slint) con material-color-utilities, la biblioteca oficial de Google.
//
// Uso (sin instalar nada en el proyecto):
//   mkdir /tmp/mcu && cd /tmp/mcu && npm install --ignore-scripts @material/material-color-utilities
//   MCU=/tmp/mcu/node_modules/@material/material-color-utilities node --import ./herramientas/resolver.mjs \
//       herramientas/paleta.mjs '#0F6E74'
const mcu = await import(`${process.env.MCU}/index.js`);
const { argbFromHex, Hct, SchemeTonalSpot, MaterialDynamicColors: M, hexFromArgb, Blend, TonalPalette } = mcu;

const semilla = process.argv[2] ?? "#0F6E74";
const roles = ["primary", "surfaceTint", "onPrimary", "primaryContainer", "onPrimaryContainer", "secondary",
  "onSecondary", "secondaryContainer", "onSecondaryContainer", "tertiary", "onTertiary", "tertiaryContainer",
  "onTertiaryContainer", "error", "onError", "errorContainer", "onErrorContainer", "background", "onBackground",
  "surface", "onSurface", "surfaceVariant", "onSurfaceVariant", "outline", "outlineVariant", "shadow", "scrim",
  "inverseSurface", "inverseOnSurface", "inversePrimary", "primaryFixed", "onPrimaryFixed", "primaryFixedDim",
  "onPrimaryFixedVariant", "secondaryFixed", "onSecondaryFixed", "secondaryFixedDim", "onSecondaryFixedVariant",
  "tertiaryFixed", "onTertiaryFixed", "tertiaryFixedDim", "onTertiaryFixedVariant", "surfaceDim", "surfaceBright",
  "surfaceContainerLowest", "surfaceContainerLow", "surfaceContainer", "surfaceContainerHigh",
  "surfaceContainerHighest"];

console.log("// --- material_palette.slint (schemes) ---");
for (const oscuro of [false, true]) {
  const s = new SchemeTonalSpot(Hct.fromInt(argbFromHex(semilla)), oscuro, 0.0);
  console.log(`        ${oscuro ? "dark" : "light"}: {`);
  for (const r of roles) console.log(`            ${r}: ${hexFromArgb(M[r].getArgb(s))},`);
  console.log("        },");
}

// Colores de estado propios («custom colors» de Material 3), armonizados con la semilla.
console.log("// --- tema.slint (estados) ---");
const estados = { exito: "#2E7D32", aviso: "#B26A00" };
for (const [nombre, hex] of Object.entries(estados)) {
  const p = TonalPalette.fromInt(Blend.harmonize(argbFromHex(hex), argbFromHex(semilla)));
  const t = (n) => hexFromArgb(p.tone(n));
  console.log(`    // ${nombre} (${hex})`);
  console.log(`    out property <color> ${nombre}: oscuro ? ${t(80)} : ${t(40)};`);
  console.log(`    out property <color> en-${nombre}: oscuro ? ${t(20)} : ${t(100)};`);
  console.log(`    out property <color> ${nombre}-contenedor: oscuro ? ${t(30)} : ${t(90)};`);
  console.log(`    out property <color> en-${nombre}-contenedor: oscuro ? ${t(90)} : ${t(10)};`);
}
