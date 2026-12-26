import * as pdfjs from 'pdfjs-dist';
import workerUrl from 'pdfjs-dist/build/pdf.worker.min.mjs?url';
pdfjs.GlobalWorkerOptions.workerSrc = workerUrl;

export async function extractPdfText(file: File): Promise<string> {
  const bytes = new Uint8Array(await file.arrayBuffer());
  const document = await pdfjs.getDocument({ data: bytes }).promise;
  const pages: string[] = [];
  for (let pageNumber = 1; pageNumber <= document.numPages; pageNumber++) {
    const page = await document.getPage(pageNumber);
    const content = await page.getTextContent();
    const line = content.items.map(item => 'str' in item ? item.str : '').filter(Boolean).join(' ');
    if (line.trim()) pages.push(line.trim());
  }
  if (!pages.length) throw new Error('No selectable text was found in that PDF.');
  return pages.join('\n\n');
}
