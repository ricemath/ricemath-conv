BEGIN { n = split(L, a, " "); for (i = 1; i <= n; i++) f[a[i]] = 1 }
{
  if (NR in f) { sub(/ -> Result<\(\), Box<dyn Error>>/, ""); pend = 1 }
  if (pend && $0 == "    Ok(())") { pend = 0; next }
  print
}
