const REPO = "vibrainstudioofficial/vibrain-commander";
const FALLBACK_RELEASE = {
  version: "v1.0.0",
  published_at: "2026-12-13",
  html_url: `https://github.com/${REPO}/releases/tag/v1.0.0`,
  setup_url: `https://github.com/${REPO}/releases/download/v1.0.0/VibrainCommander-1.0.0-win64-setup.exe`,
  setup_size: 4850000,
  portable_url: `https://github.com/${REPO}/releases/download/v1.0.0/VibrainCommander-1.0.0-win64-portable.zip`,
  portable_size: 3750000,
  checksums_url: `https://github.com/${REPO}/releases/download/v1.0.0/SHA256SUMS.txt`,
};

async function fetchLatestRelease(ctx) {
  const cache = caches.default;
  const cacheKey = new Request("https://commander.vibrain.id/__cache/latest-release.json");
  const cached = await cache.match(cacheKey);
  if (cached) {
    return cached.json();
  }

  try {
    const res = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, {
      headers: {
        "User-Agent": "Vibrain-Commander-Landing-Worker/1.0",
        Accept: "application/vnd.github+json",
      },
    });
    if (!res.ok) {
      return FALLBACK_RELEASE;
    }
    const data = await res.json();
    const assets = Array.isArray(data.assets) ? data.assets : [];

    const setupAsset = assets.find((a) => a.name && a.name.endsWith("-setup.exe"));
    const portableAsset = assets.find((a) => a.name && a.name.endsWith("-portable.zip"));
    const checksumAsset = assets.find((a) => a.name === "SHA256SUMS.txt");

    const payload = {
      version: data.tag_name || FALLBACK_RELEASE.version,
      published_at: (data.published_at || FALLBACK_RELEASE.published_at).slice(0, 10),
      html_url: data.html_url || FALLBACK_RELEASE.html_url,
      setup_url: setupAsset?.browser_download_url || FALLBACK_RELEASE.setup_url,
      setup_size: setupAsset?.size || FALLBACK_RELEASE.setup_size,
      portable_url: portableAsset?.browser_download_url || FALLBACK_RELEASE.portable_url,
      portable_size: portableAsset?.size || FALLBACK_RELEASE.portable_size,
      checksums_url: checksumAsset?.browser_download_url || FALLBACK_RELEASE.checksums_url,
    };

    const cacheResp = new Response(JSON.stringify(payload), {
      headers: {
        "Content-Type": "application/json; charset=utf-8",
        "Cache-Control": "public, max-age=600",
      },
    });
    ctx.waitUntil(cache.put(cacheKey, cacheResp.clone()));
    return payload;
  } catch {
    return FALLBACK_RELEASE;
  }
}

export default {
  async fetch(request, env, ctx) {
    const url = new URL(request.url);

    // Dynamic edge-cached GitHub Release metadata endpoint
    if (url.pathname === "/api/latest-release") {
      const release = await fetchLatestRelease(ctx);
      return new Response(JSON.stringify(release), {
        headers: {
          "Content-Type": "application/json; charset=utf-8",
          "Cache-Control": "public, max-age=300",
          "X-Content-Type-Options": "nosniff",
        },
      });
    }

    // Convenient direct download redirects
    if (url.pathname === "/download/setup") {
      const release = await fetchLatestRelease(ctx);
      return Response.redirect(release.setup_url, 302);
    }
    if (url.pathname === "/download/portable") {
      const release = await fetchLatestRelease(ctx);
      return Response.redirect(release.portable_url, 302);
    }

    // Serve static landing page assets via Cloudflare Workers Assets binding
    const assetResponse = await env.ASSETS.fetch(request);
    const headers = new Headers(assetResponse.headers);
    headers.set("X-Content-Type-Options", "nosniff");
    headers.set("X-Frame-Options", "SAMEORIGIN");
    headers.set("Referrer-Policy", "strict-origin-when-cross-origin");

    return new Response(assetResponse.body, {
      status: assetResponse.status,
      statusText: assetResponse.statusText,
      headers,
    });
  },
};
