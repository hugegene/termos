# Finding: the Pages site on its custom domain, termos.ji-eeo.com

**Date:** 2026-12-21 · **Plan:** [the GitHub Pages plan](../plans/2026-11-13-github-pages.md), "Changed 2026-12-21"

## Question

The user set up `termos.ji-eeo.com` as the custom domain of the termos Pages site: Cloudflare DNS, domain
verification, the repo's Pages setting and **Enforce HTTPS**. Does the new domain serve the site over HTTPS, and
does the old URL redirect to it? Moving the page's canonical URL, `og:url`, `og:image`, sitemap and the repo's
homepage to the new domain depends on that.

## Method

From Claude's shell on the user's Linux machine (curl 8, dig 9), with the `hugegene` token for `gh`:

```
curl -sSI https://termos.ji-eeo.com/
curl -sSI https://hugegene.github.io/termos/
curl -sSI http://termos.ji-eeo.com/
dig termos.ji-eeo.com +short
dig NS ji-eeo.com +short
dig TXT _github-pages-challenge-hugegene.ji-eeo.com +short
dig TXT _github-pages-challenge-hugegene.termos.ji-eeo.com +short
GH_TOKEN=$(gh auth token --user hugegene) gh api repos/hugegene/termos/pages \
  --jq '{cname, https_enforced, status, html_url, protected_domain_state, https_certificate: .https_certificate.state}'
```

## Results

```
https://termos.ji-eeo.com/           HTTP/2 200, server: GitHub.com, content-type: text/html, etag "6b1f7b77-36eb"
https://hugegene.github.io/termos/   HTTP/2 301, location: https://termos.ji-eeo.com/
http://termos.ji-eeo.com/            HTTP/1.1 200 OK, server: GitHub.com   (no redirect to https, also with --noproxy '*')

dig termos.ji-eeo.com      hugegene.github.io.  185.199.109.153  185.199.111.153  185.199.110.153  185.199.108.153
dig NS ji-eeo.com          trevor.ns.cloudflare.com.  barbara.ns.cloudflare.com.
TXT _github-pages-challenge-hugegene.ji-eeo.com          (empty)
TXT _github-pages-challenge-hugegene.termos.ji-eeo.com   "e8c11d9dba3f80454fbb564164fca9"

gh api …/pages  {"cname":"termos.ji-eeo.com","html_url":"https://termos.ji-eeo.com/","https_certificate":"approved",
                 "https_enforced":true,"status":null,"protected_domain_state":"verified"}
```

## Conclusions

- The site is served at `https://termos.ji-eeo.com/` by GitHub Pages with an approved certificate, and the old
  `https://hugegene.github.io/termos/` returns a 301 to it, so the repo's URLs can move to the new domain.
- The Cloudflare record is "DNS only": `dig` returns GitHub's 185.199.108–111.153 addresses, not Cloudflare's.
- The verified domain is `termos.ji-eeo.com`, not `ji-eeo.com`: the challenge TXT record sits under `termos.`.
  That protects `termos.ji-eeo.com` and its subdomains. Other subdomains of `ji-eeo.com` aren't covered.
- **Still unknown:** plain `http://termos.ji-eeo.com/` answered 200 rather than a redirect to https, though the API
  says `https_enforced: true`. That's probably the setting still propagating, minutes after it was ticked
  (an **estimate**). Re-check later.
