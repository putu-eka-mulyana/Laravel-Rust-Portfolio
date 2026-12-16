export async function downloadPagePdf({ selector = null, filename = 'portfolio.pdf', footerLink = false } = {}) {
    const target = selector ? document.querySelector(selector) : document.body;
    if (!target) throw new Error(`PDF target not found: ${selector}`);
    const [{ default: html2canvas }, { jsPDF }] = await Promise.all([
        import('html2canvas-pro'),
        import('jspdf'),
    ]);

    await document.fonts.ready;
    const links = [];
    let pageWidthPx = target.getBoundingClientRect().width;
    const canvas = await html2canvas(target, {
        backgroundColor: getComputedStyle(document.body).backgroundColor,
        useCORS: true,
        scale: Math.min(window.devicePixelRatio || 1, 2),
        windowWidth: document.documentElement.clientWidth,
        windowHeight: document.documentElement.scrollHeight,
        ignoreElements: (element) => element.matches('[data-pdf-exclude], button, .hero-link, .experience-link, .skill-lamp'),
        onclone: (clonedDocument) => {
            const root = selector ? clonedDocument.querySelector(selector) : clonedDocument.body;
            if (footerLink) {
                const footer = clonedDocument.createElement('div');
                const anchor = clonedDocument.createElement('a');
                anchor.href = location.origin;
                anchor.textContent = location.host;
                Object.assign(footer.style, { textAlign: 'center', padding: '24px 0', fontSize: '14px' });
                Object.assign(anchor.style, { color: 'inherit', textDecoration: 'underline' });
                footer.append(anchor);
                root.append(footer);
            }
            if (selector) {
                Object.assign(root.style, { boxSizing: 'content-box', width: `${pageWidthPx}px`, padding: '24px' });
                pageWidthPx += 48;
            }
            const body = root.getBoundingClientRect();
            for (const link of clonedDocument.querySelectorAll('a[href]')) {
                const url = new URL(link.getAttribute('href'), document.baseURI);
                if (!['http:', 'https:', 'mailto:', 'tel:'].includes(url.protocol)) continue;
                for (const rect of link.getClientRects()) {
                    if (rect.width && rect.height) {
                        links.push({ x: rect.left - body.left, y: rect.top - body.top, width: rect.width, height: rect.height, url: url.href });
                    }
                }
            }
        },
    });

    const pdf = new jsPDF({ unit: 'mm', format: 'a4', compress: true });
    const pageWidth = pdf.internal.pageSize.getWidth();
    const pageHeight = pdf.internal.pageSize.getHeight();
    const sliceHeight = Math.floor(canvas.width * pageHeight / pageWidth);
    const slice = document.createElement('canvas');
    slice.width = canvas.width;
    const context = slice.getContext('2d');

    for (let offset = 0; offset < canvas.height; offset += sliceHeight) {
        slice.height = Math.min(sliceHeight, canvas.height - offset);
        context.drawImage(canvas, 0, offset, canvas.width, slice.height, 0, 0, canvas.width, slice.height);
        if (offset > 0) pdf.addPage();
        pdf.addImage(slice.toDataURL('image/jpeg', 0.92), 'JPEG', 0, 0, pageWidth, slice.height * pageWidth / canvas.width);
        const pixelScale = canvas.width / pageWidthPx;
        const pageTop = offset / pixelScale;
        const pageBottom = (offset + slice.height) / pixelScale;
        const unitScale = pageWidth * pixelScale / canvas.width;
        for (const link of links) {
            const top = Math.max(link.y, pageTop);
            const bottom = Math.min(link.y + link.height, pageBottom);
            if (bottom > top) {
                pdf.link(link.x * unitScale, (top - pageTop) * unitScale, link.width * unitScale, (bottom - top) * unitScale, { url: link.url });
            }
        }
    }

    pdf.save(filename);
}
