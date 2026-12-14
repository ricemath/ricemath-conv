BEGIN {
  while ((getline x < "docs/worker-notes/lines.tmp") > 0) {
    n = split(x, a, " ")
    for (i = 1; i <= n; i++) f[a[i]] = 1
  }
}
{
  if (NR in f) { sub(/ -> Result<\(\), Box<dyn Error>>/, ""); pend = 1 }
  if (pend && $0 == "    Ok(())") { pend = 0; next }
  print
}
