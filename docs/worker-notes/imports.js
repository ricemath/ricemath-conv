const m = new WebAssembly.Module(require("fs").readFileSync(process.argv[2]));
console.log(JSON.stringify(WebAssembly.Module.imports(m)), WebAssembly.Module.exports(m).length);
