(function () {
  if (window.__gemcityRichControllerLoaded) return;
  window.__gemcityRichControllerLoaded = true;
  window.__gemcityFrontmatter = '';

  function getEditor() {
    return document.getElementById('rich-md-editor');
  }

  function findBlockAncestor(node, root) {
    let cur = node && node.nodeType === 3 ? node.parentNode : node;
    while (cur && cur !== root) {
      const tag = cur.tagName;
      if (
        tag === 'P' ||
        tag === 'DIV' ||
        tag === 'H1' ||
        tag === 'H2' ||
        tag === 'H3' ||
        tag === 'H4' ||
        tag === 'H5' ||
        tag === 'H6' ||
        tag === 'LI' ||
        tag === 'BLOCKQUOTE' ||
        tag === 'PRE'
      ) {
        return cur;
      }
      cur = cur.parentNode;
    }
    return null;
  }

  function findTagAncestor(node, root, tagName) {
    let cur = node && node.nodeType === 3 ? node.parentNode : node;
    while (cur && cur !== root) {
      if (cur.tagName === tagName) return cur;
      cur = cur.parentNode;
    }
    return null;
  }

  function placeCaretAtStart(el) {
    const sel = window.getSelection();
    if (!sel) return;
    const range = document.createRange();
    range.selectNodeContents(el);
    range.collapse(true);
    sel.removeAllRanges();
    sel.addRange(range);
  }

  function placeCaretAfter(node) {
    const sel = window.getSelection();
    if (!sel) return;
    const range = document.createRange();
    range.setStartAfter(node);
    range.collapse(true);
    sel.removeAllRanges();
    sel.addRange(range);
  }

  function isCaretAtStartOfBlock(block) {
    const sel = window.getSelection();
    if (!sel || !sel.rangeCount || !sel.isCollapsed) return false;
    const range = sel.getRangeAt(0);
    const probe = document.createRange();
    probe.selectNodeContents(block);
    probe.setEnd(range.startContainer, range.startOffset);
    return probe.toString().length === 0;
  }

  function toggleInlineTag(root, tagName) {
    const sel = window.getSelection();
    if (!sel || !sel.rangeCount) return;
    const range = sel.getRangeAt(0);
    if (!root.contains(range.commonAncestorContainer)) return;

    const existing = findTagAncestor(range.commonAncestorContainer, root, tagName);
    if (existing) {
      const parent = existing.parentNode;
      const frag = document.createDocumentFragment();
      let lastNode = null;
      while (existing.firstChild) {
        lastNode = existing.firstChild;
        frag.appendChild(existing.firstChild);
      }
      parent.replaceChild(frag, existing);
      if (lastNode) placeCaretAfter(lastNode);
      return;
    }

    const wrapper = document.createElement(tagName.toLowerCase());
    if (range.collapsed) {
      wrapper.textContent = tagName === 'CODE' ? 'code' : 'highlight';
      range.insertNode(wrapper);
      const nextRange = document.createRange();
      nextRange.selectNodeContents(wrapper);
      sel.removeAllRanges();
      sel.addRange(nextRange);
    } else {
      const extracted = range.extractContents();
      wrapper.appendChild(extracted);
      range.insertNode(wrapper);
      placeCaretAfter(wrapper);
    }
  }

  function convertBlockTag(block, newTag) {
    const el = document.createElement(newTag);
    while (block.firstChild) {
      el.appendChild(block.firstChild);
    }
    if (!el.firstChild) {
      el.appendChild(document.createElement('br'));
    }
    block.parentNode.replaceChild(el, block);
    placeCaretAtStart(el);
    return el;
  }

  function tryLiveMarkdownShortcuts(root) {
    const sel = window.getSelection();
    if (!sel || !sel.rangeCount || !sel.isCollapsed) return false;
    const range = sel.getRangeAt(0);
    if (range.startContainer.nodeType !== 3) return false;

    const textNode = range.startContainer;
    const offset = range.startOffset;
    const before = textNode.data.slice(0, offset);
    const block = findBlockAncestor(textNode, root);

    // 1. Block-level shortcuts triggered after typing a space at start of paragraph
    if (block && (block.tagName === 'P' || block.tagName === 'DIV') && !findTagAncestor(block, root, 'PRE')) {
      const fullBefore = (() => {
        const r = document.createRange();
        r.selectNodeContents(block);
        r.setEnd(textNode, offset);
        return r.toString().replace(/\u00a0/g, ' ');
      })();

      let matchedTag = null;
      let listCmd = null;
      if (/^#{1,6} $/.test(fullBefore)) {
        const level = fullBefore.trim().length;
        matchedTag = 'h' + level;
      } else if (fullBefore === '> ') {
        matchedTag = 'blockquote';
      } else if (fullBefore === '- ' || fullBefore === '* ') {
        listCmd = 'insertUnorderedList';
      } else if (fullBefore === '1. ') {
        listCmd = 'insertOrderedList';
      }

      if (matchedTag || listCmd) {
        // Delete the typed prefix (`# `, `> `, `- `, `1. `)
        const delRange = document.createRange();
        delRange.selectNodeContents(block);
        delRange.setEnd(textNode, offset);
        delRange.deleteContents();

        if (matchedTag === 'blockquote') {
          const bq = document.createElement('blockquote');
          const p = document.createElement('p');
          while (block.firstChild) p.appendChild(block.firstChild);
          if (!p.firstChild) p.appendChild(document.createElement('br'));
          bq.appendChild(p);
          block.parentNode.replaceChild(bq, block);
          placeCaretAtStart(p);
        } else if (matchedTag) {
          convertBlockTag(block, matchedTag);
        } else if (listCmd) {
          placeCaretAtStart(block);
          document.execCommand(listCmd, false, null);
        }
        return true;
      }
    }

    // 2. Inline live shortcuts (`**bold**`, `~~strike~~`, `==highlight==`, `` `code` ``, `*italic*`)
    if (findTagAncestor(textNode, root, 'CODE') || findTagAncestor(textNode, root, 'PRE')) {
      return false;
    }

    const rules = [
      { re: /\*\*([^*\n]+)\*\*$/, tag: 'strong' },
      { re: /~~([^~\n]+)~~$/, tag: 'del' },
      { re: /==([^=\n]+)==$/, tag: 'mark' },
      { re: /`([^`\n]+)`$/, tag: 'code' },
      { re: /(?:^|[^*])\*([^*\n]+)\*$/, tag: 'em', singleStar: true },
    ];

    for (const rule of rules) {
      const m = before.match(rule.re);
      if (!m) continue;
      let matchStart = m.index;
      if (rule.singleStar && m[0].length > m[1].length + 2) {
        matchStart += 1;
      }
      const innerText = m[1];
      if (!innerText || !innerText.trim()) continue;

      const tailText = textNode.data.slice(offset);
      const headText = textNode.data.slice(0, matchStart);
      const parent = textNode.parentNode;

      const formatted = document.createElement(rule.tag);
      formatted.textContent = innerText;

      const afterNode = document.createTextNode(tailText.length > 0 ? tailText : '\u200B');
      if (headText.length > 0) {
        textNode.data = headText;
        parent.insertBefore(formatted, textNode.nextSibling);
        parent.insertBefore(afterNode, formatted.nextSibling);
      } else {
        parent.insertBefore(formatted, textNode);
        parent.insertBefore(afterNode, textNode);
        parent.removeChild(textNode);
      }

      const nextRange = document.createRange();
      nextRange.setStart(afterNode, tailText.length > 0 ? 0 : 1);
      nextRange.collapse(true);
      sel.removeAllRanges();
      sel.addRange(nextRange);
      return true;
    }

    return false;
  }

  function serializeInline(node) {
    if (node.nodeType === 3) {
      return node.data.replace(/\u200B/g, '').replace(/\u00a0/g, ' ');
    }
    if (node.nodeType !== 1) return '';
    const el = node;
    const raw = el.getAttribute('data-md-raw');
    if (raw) return raw;

    const tag = el.tagName;
    if (tag === 'BR') return '\n';

    let inner = '';
    for (const child of el.childNodes) {
      inner += serializeInline(child);
    }

    if (tag === 'STRONG' || tag === 'B') {
      return inner.trim() ? `**${inner}**` : inner;
    }
    if (tag === 'EM' || tag === 'I') {
      return inner.trim() ? `*${inner}*` : inner;
    }
    if (tag === 'DEL' || tag === 'S' || tag === 'STRIKE') {
      return inner.trim() ? `~~${inner}~~` : inner;
    }
    if (tag === 'MARK') {
      return inner.trim() ? `==${inner}==` : inner;
    }
    if (tag === 'CODE') {
      return inner ? '`' + inner + '`' : '';
    }
    if (tag === 'A') {
      const href = el.getAttribute('href') || '';
      return href ? `[${inner}](${href})` : inner;
    }
    return inner;
  }

  function serializeList(listEl, indent) {
    const ordered = listEl.tagName === 'OL';
    const lines = [];
    let idx = 1;
    for (const child of listEl.children) {
      if (child.tagName !== 'LI') continue;
      let lineText = '';
      const subBlocks = [];
      let checkboxPrefix = '';

      for (const n of child.childNodes) {
        if (n.nodeType === 1 && n.tagName === 'INPUT' && n.type === 'checkbox') {
          checkboxPrefix = n.checked ? '[x] ' : '[ ] ';
        } else if (n.nodeType === 1 && (n.tagName === 'UL' || n.tagName === 'OL')) {
          subBlocks.push(serializeList(n, indent + '  '));
        } else if (n.nodeType === 1 && (n.tagName === 'P' || n.tagName === 'DIV')) {
          lineText += serializeInline(n);
        } else {
          lineText += serializeInline(n);
        }
      }

      const bullet = ordered ? `${idx}. ` : '- ';
      const cleaned = lineText.replace(/\n+$/, '').trim();
      lines.push(`${indent}${bullet}${checkboxPrefix}${cleaned}`);
      for (const sub of subBlocks) {
        if (sub) lines.push(sub);
      }
      idx += 1;
    }
    return lines.join('\n');
  }

  function serializeBlock(node) {
    if (node.nodeType === 3) {
      const txt = node.data.replace(/\u200B/g, '').replace(/\u00a0/g, ' ').trim();
      return txt;
    }
    if (node.nodeType !== 1) return '';
    const el = node;
    const raw = el.getAttribute('data-md-raw');
    if (raw) return raw;

    const tag = el.tagName;
    if (tag === 'HR') return '---';
    if (tag === 'PRE') {
      const code = el.textContent.replace(/\u200B/g, '').replace(/\n$/, '');
      return '```\n' + code + '\n```';
    }
    if (/^H[1-6]$/.test(tag)) {
      const level = parseInt(tag.slice(1), 10);
      const txt = serializeInline(el).replace(/\n+/g, ' ').trim();
      return txt ? '#'.repeat(level) + ' ' + txt : '';
    }
    if (tag === 'BLOCKQUOTE') {
      const innerBlocks = [];
      for (const child of el.childNodes) {
        const b = serializeBlock(child);
        if (b) innerBlocks.push(b);
      }
      const joined = innerBlocks.join('\n\n');
      return joined
        .split('\n')
        .map((l) => (l.length ? '> ' + l : '>'))
        .join('\n');
    }
    if (tag === 'UL' || tag === 'OL') {
      return serializeList(el, '');
    }
    if (tag === 'TABLE') {
      const rows = Array.from(el.querySelectorAll('tr'));
      if (!rows.length) return '';
      const mdRows = rows.map((tr) =>
        '| ' +
        Array.from(tr.children)
          .map((cell) => serializeInline(cell).replace(/\n/g, ' ').trim())
          .join(' | ') +
        ' |'
      );
      if (mdRows.length >= 1) {
        const colCount = rows[0].children.length;
        const sep = '| ' + Array(colCount).fill('---').join(' | ') + ' |';
        mdRows.splice(1, 0, sep);
      }
      return mdRows.join('\n');
    }

    // P, DIV, or generic container
    let text = '';
    for (const child of el.childNodes) {
      text += serializeInline(child);
    }
    // Clean single trailing <br> browser placeholder inside empty paragraphs
    text = text.replace(/\n$/, '');
    return text;
  }

  window.__gemcitySerializeMd = function () {
    const root = getEditor();
    if (!root) return null;
    const blocks = [];
    for (const child of root.childNodes) {
      const md = serializeBlock(child);
      if (md !== '' || child.tagName === 'HR') {
        blocks.push(md);
      }
    }
    const body = blocks.join('\n\n');
    const fm = window.__gemcityFrontmatter || '';
    if (!fm) return body;
    return fm + (fm.endsWith('\n') ? '' : '\n') + body;
  };

  window.__gemcityFormat = function (action) {
    // 1. If Source/Split textarea is active, apply Markdown wrapping directly
    const ta = document.getElementById('story-editor');
    if (ta && !getEditor()) {
      const map = {
        h1: ['# ', '', 'Heading 1'],
        h2: ['## ', '', 'Heading 2'],
        h3: ['### ', '', 'Heading 3'],
        p: ['', '', ''],
        bold: ['**', '**', 'bold text'],
        italic: ['*', '*', 'italic text'],
        strike: ['~~', '~~', 'strikethrough'],
        highlight: ['==', '==', 'highlight'],
        code: ['`', '`', 'code'],
        quote: ['> ', '', 'Quote'],
        ul: ['- ', '', 'List item'],
        ol: ['1. ', '', 'List item'],
        hr: ['\n---\n', '', ''],
      };
      const spec = map[action];
      if (!spec) return ta.value;
      const [prefix, suffix, ph] = spec;
      const start = ta.selectionStart ?? ta.value.length;
      const end = ta.selectionEnd ?? ta.value.length;
      const selected = ta.value.substring(start, end) || ph;
      const inserted = prefix + selected + suffix;
      const next = ta.value.substring(0, start) + inserted + ta.value.substring(end);
      ta.value = next;
      ta.focus();
      const sStart = start + prefix.length;
      ta.setSelectionRange(sStart, sStart + selected.length);
      return next;
    }

    // 2. Unified Continuous Rich Markdown Editor (`#rich-md-editor`)
    const root = getEditor();
    if (!root) return null;
    root.focus();

    const sel = window.getSelection();
    const anchor = sel && sel.rangeCount ? sel.anchorNode : null;
    const block = anchor ? findBlockAncestor(anchor, root) : null;

    if (action === 'bold') {
      document.execCommand('bold', false, null);
    } else if (action === 'italic') {
      document.execCommand('italic', false, null);
    } else if (action === 'strike') {
      document.execCommand('strikeThrough', false, null);
    } else if (action === 'highlight') {
      toggleInlineTag(root, 'MARK');
    } else if (action === 'code') {
      toggleInlineTag(root, 'CODE');
    } else if (action === 'h1' || action === 'h2' || action === 'h3' || action === 'p') {
      const want = action.toUpperCase();
      if (block && block.tagName === want && action !== 'p') {
        document.execCommand('formatBlock', false, 'P');
      } else {
        document.execCommand('formatBlock', false, want);
      }
    } else if (action === 'quote') {
      const existingBq = anchor ? findTagAncestor(anchor, root, 'BLOCKQUOTE') : null;
      if (existingBq) {
        document.execCommand('formatBlock', false, 'P');
      } else {
        document.execCommand('formatBlock', false, 'BLOCKQUOTE');
      }
    } else if (action === 'ul') {
      document.execCommand('insertUnorderedList', false, null);
    } else if (action === 'ol') {
      document.execCommand('insertOrderedList', false, null);
    } else if (action === 'hr') {
      document.execCommand('insertHorizontalRule', false, null);
    }

    return window.__gemcitySerializeMd();
  };

  window.__gemcityInitRichEditor = function (bodyHtml, frontmatterRaw) {
    const el = getEditor();
    if (!el) return;
    window.__gemcityFrontmatter = frontmatterRaw || '';
    try {
      document.execCommand('defaultParagraphSeparator', false, 'p');
    } catch (_) {}

    el.innerHTML = bodyHtml || '<p><br></p>';

    if (el.dataset.gemcityBound === '1') return;
    el.dataset.gemcityBound = '1';

    el.addEventListener('paste', function (evt) {
      evt.preventDefault();
      const text = (evt.clipboardData || window.clipboardData).getData('text/plain') || '';
      if (!text) return;
      document.execCommand('insertText', false, text);
    });

    el.addEventListener('keydown', function (evt) {
      const mod = evt.ctrlKey || evt.metaKey;
      if (mod) {
        const k = evt.key.toLowerCase();
        if (k === 'b') {
          evt.preventDefault();
          document.execCommand('bold', false, null);
          return;
        }
        if (k === 'i') {
          evt.preventDefault();
          document.execCommand('italic', false, null);
          return;
        }
        if (evt.shiftKey && k === 'x') {
          evt.preventDefault();
          document.execCommand('strikeThrough', false, null);
          return;
        }
        if (k === '1' || k === '2' || k === '3') {
          evt.preventDefault();
          window.__gemcityFormat('h' + k);
          return;
        }
        if (k === '0') {
          evt.preventDefault();
          window.__gemcityFormat('p');
          return;
        }
      }

      if (evt.key === 'Tab') {
        const sel = window.getSelection();
        const li = sel && sel.rangeCount ? findTagAncestor(sel.anchorNode, el, 'LI') : null;
        evt.preventDefault();
        if (li) {
          document.execCommand(evt.shiftKey ? 'outdent' : 'indent', false, null);
        } else {
          document.execCommand('insertText', false, '  ');
        }
        return;
      }

      if (evt.key === 'Backspace') {
        const sel = window.getSelection();
        if (sel && sel.rangeCount && sel.isCollapsed) {
          const block = findBlockAncestor(sel.anchorNode, el);
          if (block && /^H[1-6]$/.test(block.tagName) && isCaretAtStartOfBlock(block)) {
            evt.preventDefault();
            convertBlockTag(block, 'p');
            return;
          }
          const bq = findTagAncestor(sel.anchorNode, el, 'BLOCKQUOTE');
          if (bq && block && isCaretAtStartOfBlock(block) && block.textContent.trim() === '') {
            evt.preventDefault();
            const p = document.createElement('p');
            p.appendChild(document.createElement('br'));
            bq.parentNode.insertBefore(p, bq.nextSibling);
            block.remove();
            if (!bq.textContent.trim()) bq.remove();
            placeCaretAtStart(p);
            return;
          }
        }
      }

      if (evt.key === 'Enter' && !evt.shiftKey) {
        const sel = window.getSelection();
        if (sel && sel.rangeCount && sel.isCollapsed) {
          const block = findBlockAncestor(sel.anchorNode, el);
          if (block && (block.tagName === 'P' || block.tagName === 'DIV')) {
            const rawTxt = block.textContent.replace(/\u200B/g, '').trim();
            if (rawTxt === '---' || rawTxt === '***') {
              evt.preventDefault();
              const hr = document.createElement('hr');
              const p = document.createElement('p');
              p.appendChild(document.createElement('br'));
              block.parentNode.insertBefore(hr, block);
              block.parentNode.replaceChild(p, block);
              placeCaretAtStart(p);
              return;
            }
          }
        }
      }
    });

    el.addEventListener('input', function () {
      tryLiveMarkdownShortcuts(el);
    });
  };
})();
