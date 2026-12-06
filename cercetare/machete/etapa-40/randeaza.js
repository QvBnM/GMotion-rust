const { chromium } = require('playwright');
(async () => {
  const [html, out] = [process.argv[2], process.argv[3]];
  const b = await chromium.launch();
  const p = await b.newPage({ viewport: { width: 1440, height: 900 } });
  await p.goto('file://' + html);
  for (const id of ['p1','p2','p3']) {
    await p.locator('#' + id).screenshot({ path: `${out}/${id}.png` });
  }
  await b.close();
})();
