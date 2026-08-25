// Standalone redirect for the ORIGINAL deployment of this site, which lives in
// a different Cloudflare account (Christian.aviles.lol@gmail.com's,
// b389d17ef0ec82ed556ca28c472898b7) and therefore cannot be reached by a
// `wrangler deploy` authenticated as dan.j.bednarski@gmail.com.
//
// The site itself now lives at https://112358132134.xyz/ (worker `p` in
// dan.j.bednarski's account, which owns that zone). Deploying this worker over
// the old `p` script sends every old link to the new home.
//
//   npx wrangler login          # sign in as Christian.aviles.lol@gmail.com
//   npx wrangler deploy         # from this directory
//
// Deploying this REPLACES the old terminal at p.ricklypears.workers.dev. Its KV
// namespace (f3812ac28376449694b980dde594991f) is left untouched; it held no
// guestbook posts, and the journal ciphertext is re-uploaded to the new host by
// the com.pears.journal-upload launchd job.
const CANONICAL = "https://112358132134.xyz";

export default {
  fetch(request) {
    const url = new URL(request.url);
    return Response.redirect(CANONICAL + url.pathname + url.search, 301);
  },
};
