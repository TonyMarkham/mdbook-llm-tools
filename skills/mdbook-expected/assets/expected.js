"use strict";

/*
 * Expected-result blocks for mdBook.
 *
 * Gives two kinds of expected result the same box: a coloured header holding a
 * collapse chevron, a tick icon and the label "Expected result", above a tinted
 * body.
 *
 * - A code block carrying the `expected-result` class: literal output the
 *   reader compares against, as in ```text expected-result.
 * - A blockquote whose first line is `[!EXPECTED]`: an expected result
 *   described in prose. mdBook does not know this tag, so it renders a plain
 *   blockquote with the tag as its first paragraph; this script removes the
 *   tag and builds the box around the rest.
 *
 * Neither gets a copy button: an expected result is read, not reused.
 *
 * Wrapped in a function so nothing leaks into the page's global scope.
 */
(() => {
  const CODE_CLASS = "expected-result";
  const PROSE_MARKER = "[!EXPECTED]";
  const LABEL = "Expected result";
  const SVG_NAMESPACE = "http://www.w3.org/2000/svg";

  let blockCount = 0;

  // A circled tick, drawn inline so it also shows when the book is opened
  // straight from disk.
  function createIcon() {
    const wrapper = document.createElement("span");
    wrapper.className = "expected-icon";
    wrapper.setAttribute("aria-hidden", "true");

    const svg = document.createElementNS(SVG_NAMESPACE, "svg");
    svg.setAttribute("viewBox", "0 0 16 16");
    svg.setAttribute("focusable", "false");

    const circle = document.createElementNS(SVG_NAMESPACE, "circle");
    circle.setAttribute("cx", "8");
    circle.setAttribute("cy", "8");
    circle.setAttribute("r", "7");

    const tick = document.createElementNS(SVG_NAMESPACE, "path");
    tick.setAttribute("d", "M4.6 8.3l2.2 2.2 4.6-4.8");

    svg.append(circle, tick);
    wrapper.append(svg);
    return wrapper;
  }

  function createToggle(target, container) {
    blockCount += 1;

    if (!target.id) {
      target.id = `expected-block-${blockCount}`;
    }

    const button = document.createElement("button");
    button.className = "expected-toggle";
    button.type = "button";
    button.setAttribute("aria-controls", target.id);
    button.setAttribute("aria-expanded", "true");
    button.setAttribute("aria-label", `Collapse ${LABEL.toLowerCase()}`);
    button.title = `Collapse ${LABEL.toLowerCase()}`;

    const icon = document.createElement("span");
    icon.setAttribute("aria-hidden", "true");
    icon.textContent = "▾";
    button.append(icon);

    button.addEventListener("click", () => {
      const collapse = button.getAttribute("aria-expanded") === "true";
      const action = collapse ? "Expand" : "Collapse";
      target.hidden = collapse;
      container.classList.toggle("is-collapsed", collapse);
      button.setAttribute("aria-expanded", String(!collapse));
      button.setAttribute("aria-label", `${action} ${LABEL.toLowerCase()}`);
      button.title = `${action} ${LABEL.toLowerCase()}`;
      icon.textContent = collapse ? "▸" : "▾";
    });

    return button;
  }

  function createHeader(target, container) {
    const header = document.createElement("div");
    header.className = "expected-header";

    const label = document.createElement("span");
    label.className = "expected-label";
    label.textContent = LABEL;

    header.append(createToggle(target, container), createIcon(), label);
    return header;
  }

  function initializeCodeBlocks() {
    for (const code of document.querySelectorAll(`pre > code.${CODE_CLASS}`)) {
      const pre = code.parentElement;

      if (!pre || pre.closest(".expected-container")) {
        continue;
      }

      const container = document.createElement("div");
      container.className = "expected-container expected-container--code";
      pre.before(container);
      container.append(createHeader(pre, container), pre);
    }
  }

  function initializeProseBlocks() {
    for (const quote of document.querySelectorAll("main blockquote")) {
      const marker = quote.firstElementChild;

      if (!marker || marker.textContent.trim() !== PROSE_MARKER) {
        continue;
      }

      marker.remove();

      const content = document.createElement("div");
      content.className = "expected-content";

      while (quote.firstChild) {
        content.append(quote.firstChild);
      }

      quote.className = "expected-container expected-container--prose";
      quote.append(createHeader(content, quote), content);
    }
  }

  try {
    initializeCodeBlocks();
    initializeProseBlocks();
  } catch (error) {
    console.error("Expected-result blocks could not be initialized.", error);
  }
})();
