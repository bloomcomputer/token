import * as fs from "fs/promises";
import { JSDOM } from "jsdom";

import { extractHTML } from "../embed_extension/lib/util/extract_html";

// Get all HTML files in __dirname__/dataset/*.html
const htmlFiles = await fs.readdir(`${__dirname}/dataset`);

// For each, read the file and load it within JSDOM.
for (const filepath of htmlFiles) {
  const html = await fs.readFile(`${__dirname}/dataset/${filepath}`, "utf-8");

  // Load the HTML into JSDOM
  const dom = new JSDOM(html);
  const resultHTML = extractHTML(
    dom.window.document.title,
    dom.window.document.body as HTMLBodyElement
  );

  // Write the result to a file.
  await fs.writeFile(`${__dirname}/output/${filepath}`, resultHTML);

  console.log(`Extracted HTML for ${filepath}`);
}
