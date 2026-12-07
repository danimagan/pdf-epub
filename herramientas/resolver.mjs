// material-color-utilities importa sus módulos sin la extensión «.js», que Node exige: se la añadimos.
import { registerHooks } from "node:module";
registerHooks({
  resolve(spec, ctx, next) {
    try { return next(spec, ctx); }
    catch (e) { if (spec.startsWith(".") && !spec.endsWith(".js")) return next(spec + ".js", ctx); throw e; }
  },
});
