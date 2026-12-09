"use strict";

/*
 * Step cards for mdBook.
 *
 * Wraps each numbered step and sub-step in a <section class="step-card">, which steps.css
 * draws as a card: a title bar in the card's colour, holding a collapse
 * chevron and the step heading, above the step's content. A step is a "###"
 * heading whose text starts with a number and a full stop, optionally after a
 * capital letter: "### 1.", "### S1.", "### C1.". It can sit in any section of
 * a page.
 *
 * A blockquote whose first line is [!PURPOSE], [!SETUP], [!TEARDOWN] or
 * [!NEXT] becomes a card of the same kind, titled "Purpose", "Setup",
 * "Teardown" or "Next", each in its own colour. mdBook does not know these tags, so it renders a plain blockquote
 * with the tag as its first paragraph; this script removes the tag. A link in a
 * Setup or Teardown card opens its page in a dialog over this one, when the
 * book is served over HTTP; opened from disk, the link navigates as usual.
 *
 * A page marks its steps in one of two ways:
 *
 * - With markers: each step and sub-step sits between <!-- BEGIN:<id> --> and
 *   <!-- END:<id> --> comments, which mdBook passes through to <main>. A card
 *   holds everything between its two markers, so a sub-step, "### 1.1.",
 *   between the markers of its step becomes a card inside that step's card,
 *   and anything after the sub-step's END marker is back in the step's card.
 * - Without markers, for pages written before markers existed: a step card
 *   holds its heading and everything after it, up to the next step, the next
 *   h1 or h2, or a Purpose, Setup, Teardown or Next card.
 *
 * A page with any marker uses markers for all its steps.
 *
 * mdBook renders a page as flat siblings inside <main>, so this only moves
 * existing elements. It can run before or after other scripts that wrap code
 * blocks or callouts: moving an element keeps its event listeners.
 */

const STEP_HEADING_PATTERN = /^[A-Z]?\d+\./;
// A step or sub-step heading on a page with markers: "1.", "S1.", "1.1.".
const MARKED_STEP_HEADING_PATTERN = /^[A-Z]?\d+(?:\.\d+)?\.(?:\s|$)/;
const MARKER_PATTERN = /^\s*(BEGIN|END):(\S*)\s*$/;
const MARKER_ID_PATTERN = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const STEP_CARD_CLASS = "step-card";
const SUB_STEP_CARD_CLASS = "step-card--sub";
const CALLOUT_CARDS = {
  "[!PURPOSE]": { kind: "purpose", label: "Purpose" },
  "[!SETUP]": { kind: "setup", label: "Setup" },
  "[!TEARDOWN]": { kind: "teardown", label: "Teardown" },
  "[!NEXT]": { kind: "next", label: "Next" },
};
const DIALOG_KINDS = ["setup", "teardown"];
// Set on the page shown inside the dialog, so steps.css can hide mdBook's
// sidebar, menu bar and page arrows there.
const IN_DIALOG_CLASS = "step-card-in-dialog";
const DIALOG_PARAMETER = "step-card-dialog";
const DIALOG_CLOSE_MESSAGE = "step-card-dialog-close";

let cardCount = 0;

function endsCard(node) {
  if (node.tagName === "H1" || node.tagName === "H2") {
    return true;
  }

  return node.classList.contains("step-card--callout");
}

function isStepHeading(node) {
  return node.tagName === "H3" && STEP_HEADING_PATTERN.test(node.textContent.trim());
}

// Turns each top-level [!PURPOSE], [!SETUP], [!TEARDOWN] and [!NEXT]
// blockquote into a card, with a title element in place of the tag.
function initializeCalloutCards() {
  for (const quote of document.querySelectorAll("main > blockquote")) {
    const marker = quote.firstElementChild;
    const callout = marker && CALLOUT_CARDS[marker.textContent.trim()];

    if (!callout) {
      continue;
    }

    marker.remove();

    const card = document.createElement("section");
    card.className = `${STEP_CARD_CLASS} step-card--callout step-card--${callout.kind}`;
    card.setAttribute("aria-label", callout.label);

    const title = document.createElement("p");
    title.className = "step-card-title";
    title.textContent = callout.label;

    card.append(title);

    while (quote.firstChild) {
      card.append(quote.firstChild);
    }

    quote.replaceWith(card);
  }
}

// The BEGIN or END marker a node is, or null.
function readMarker(node) {
  if (node.nodeType !== Node.COMMENT_NODE) {
    return null;
  }

  const match = MARKER_PATTERN.exec(node.data);
  return match ? { kind: match[1], id: match[2] } : null;
}

function hasMarkers(main) {
  return [...main.childNodes].some((node) => readMarker(node));
}

function reportMarkerError(message) {
  console.error(`Step cards: ${message}`);
}

// Builds the cards of a page with markers. Each BEGIN opens a card inside the
// innermost open one, and its END closes it; the marker comments are removed.
function initializeMarkedStepCards(main) {
  const open = [];
  const seen = new Set();

  for (const node of [...main.childNodes]) {
    const marker = readMarker(node);

    if (!marker) {
      if (open.length > 0 && node.nodeType === Node.ELEMENT_NODE) {
        open[open.length - 1].card.append(node);
      }

      continue;
    }

    if (!MARKER_ID_PATTERN.test(marker.id)) {
      reportMarkerError(
        `"${marker.kind}:${marker.id}" needs an id of lowercase letters, digits and hyphens.`,
      );
    }

    if (marker.kind === "BEGIN") {
      if (seen.has(marker.id)) {
        reportMarkerError(`BEGIN:${marker.id} is used more than once on this page.`);
      }

      seen.add(marker.id);

      const card = document.createElement("section");
      card.className = STEP_CARD_CLASS;
      card.dataset.stepId = marker.id;

      if (open.length > 0) {
        card.classList.add(SUB_STEP_CARD_CLASS);
        open[open.length - 1].card.append(card);
      } else {
        node.before(card);
      }

      open.push({ id: marker.id, card });
    } else {
      const index = open.findLastIndex((entry) => entry.id === marker.id);

      if (index === -1) {
        reportMarkerError(`END:${marker.id} has no open BEGIN:${marker.id} before it.`);
      } else {
        for (const entry of open.splice(index).slice(1)) {
          reportMarkerError(`BEGIN:${entry.id} is closed by END:${marker.id}, not END:${entry.id}.`);
        }
      }
    }

    node.remove();
  }

  for (const entry of open) {
    reportMarkerError(`BEGIN:${entry.id} has no END:${entry.id}.`);
  }

  for (const card of main.querySelectorAll(`section.${STEP_CARD_CLASS}[data-step-id]`)) {
    const heading = card.firstElementChild;
    const id = card.dataset.stepId;

    if (
      !heading ||
      heading.tagName !== "H3" ||
      !MARKED_STEP_HEADING_PATTERN.test(heading.textContent.trim())
    ) {
      reportMarkerError(`BEGIN:${id} is not followed by a step heading, such as "### 1." or "### 1.1.".`);
    } else if (heading.id) {
      card.setAttribute("aria-labelledby", heading.id);
    }

    for (const node of card.children) {
      if (node.tagName === "H1" || node.tagName === "H2") {
        const hashes = "#".repeat(Number(node.tagName[1]));
        reportMarkerError(`BEGIN:${id} holds a "${hashes}" heading; put END:${id} before it.`);
      }
    }
  }

  for (const heading of main.querySelectorAll("h3")) {
    if (
      MARKED_STEP_HEADING_PATTERN.test(heading.textContent.trim()) &&
      !(heading.parentElement.dataset.stepId && heading.parentElement.firstElementChild === heading)
    ) {
      reportMarkerError(`"${heading.textContent.trim()}" is not directly after a BEGIN marker.`);
    }
  }
}

// Builds the cards of a page without markers, from its step headings.
function initializeHeadingStepCards(main) {
  let card = null;

  for (const node of [...main.children]) {
    if (isStepHeading(node)) {
      card = document.createElement("section");
      card.className = STEP_CARD_CLASS;

      if (node.id) {
        card.setAttribute("aria-labelledby", node.id);
      }

      node.before(card);
    } else if (endsCard(node)) {
      card = null;
    }

    if (card) {
      card.append(node);
    }
  }
}

function initializeStepCards() {
  for (const main of document.querySelectorAll("main")) {
    if (hasMarkers(main)) {
      initializeMarkedStepCards(main);
    } else {
      initializeHeadingStepCards(main);
    }
  }
}

function createToggle(body, card, name) {
  const button = document.createElement("button");
  button.className = "step-card-toggle";
  button.type = "button";
  button.setAttribute("aria-controls", body.id);
  button.setAttribute("aria-expanded", "true");
  button.setAttribute("aria-label", `Collapse ${name}`);
  button.title = `Collapse ${name}`;

  const chevron = document.createElement("span");
  chevron.setAttribute("aria-hidden", "true");
  chevron.textContent = "▾";
  button.append(chevron);

  button.addEventListener("click", () => {
    const collapse = button.getAttribute("aria-expanded") === "true";
    const action = collapse ? "Expand" : "Collapse";
    body.hidden = collapse;
    card.classList.toggle("is-collapsed", collapse);
    button.setAttribute("aria-expanded", String(!collapse));
    button.setAttribute("aria-label", `${action} ${name}`);
    button.title = `${action} ${name}`;
    chevron.textContent = collapse ? "▸" : "▾";
  });

  return button;
}

// Gives every card a header, holding the chevron and its title, and a body
// holding the rest, which the chevron hides and shows.
function initializeCardHeaders() {
  for (const card of document.querySelectorAll(`main section.${STEP_CARD_CLASS}`)) {
    const title = card.firstElementChild;

    if (!title || card.querySelector(":scope > .step-card-header")) {
      continue;
    }

    cardCount += 1;

    const body = document.createElement("div");
    body.className = "step-card-body";
    body.id = `step-card-body-${cardCount}`;

    while (title.nextSibling) {
      body.append(title.nextSibling);
    }

    const header = document.createElement("div");
    header.className = "step-card-header";
    title.before(header);
    header.append(createToggle(body, card, title.textContent.trim()), title);
    card.append(body);
  }
}

// The dialog Setup and Teardown pages open in: a title bar with a close
// button, above the page in an iframe. Built on first use.
let dialog = null;

function openDialog(href, titleText) {
  if (!dialog) {
    dialog = document.createElement("dialog");
    dialog.className = "step-card-dialog";

    const header = document.createElement("div");
    header.className = "step-card-dialog-header";

    const title = document.createElement("span");
    title.className = "step-card-dialog-title";

    const close = document.createElement("button");
    close.className = "step-card-dialog-close";
    close.type = "button";
    close.setAttribute("aria-label", "Close");
    close.title = "Close";
    close.textContent = "✕";
    close.addEventListener("click", () => dialog.close());

    header.append(title, close);

    const frame = document.createElement("iframe");
    frame.className = "step-card-dialog-frame";

    dialog.append(header, frame);

    // A click on the backdrop, outside the dialog's box, closes it. Escape
    // closes it too, as for any modal <dialog>.
    dialog.addEventListener("click", (event) => {
      if (event.target === dialog) {
        dialog.close();
      }
    });

    // Unload the page when the dialog closes, so nothing keeps running in it.
    dialog.addEventListener("close", () => {
      frame.removeAttribute("src");
    });

    // Escape pressed on the dialog's own title bar or button.
    document.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && dialog.open) {
        event.preventDefault();
        dialog.close();
      }
    });

    // Escape pressed inside the page: see markPageInDialog.
    window.addEventListener("message", (event) => {
      if (
        event.origin === location.origin &&
        event.source === frame.contentWindow &&
        event.data &&
        event.data.type === DIALOG_CLOSE_MESSAGE
      ) {
        dialog.close();
      }
    });

    document.body.append(dialog);
  }

  const url = new URL(href);
  url.searchParams.set(DIALOG_PARAMETER, "");

  dialog.querySelector(".step-card-dialog-title").textContent = titleText;
  dialog.querySelector(".step-card-dialog-frame").src = url.href;
  dialog.showModal();
}

function initializeDialogLinks() {
  // An iframe cannot load pages from disk reliably, so from disk the links
  // navigate as usual.
  if (!location.protocol.startsWith("http") || typeof HTMLDialogElement !== "function") {
    return;
  }

  for (const kind of DIALOG_KINDS) {
    const label = CALLOUT_CARDS[`[!${kind.toUpperCase()}]`].label;

    for (const link of document.querySelectorAll(`main .step-card--${kind} a[href]`)) {
      link.addEventListener("click", (event) => {
        // Let a modified click, such as one opening a new tab, do what it does.
        if (event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) {
          return;
        }

        event.preventDefault();
        openDialog(link.href, `${label}: ${link.textContent.trim()}`);
      });
    }
  }
}

// A page shown inside the dialog: mark it, so steps.css hides mdBook's
// sidebar, menu bar and page arrows. The dialog asks for this with a query
// parameter, so a book embedded in some other site's iframe keeps them.
function markPageInDialog() {
  if (!new URLSearchParams(location.search).has(DIALOG_PARAMETER)) {
    return;
  }

  document.documentElement.classList.add(IN_DIALOG_CLASS);
  document.documentElement.classList.remove("sidebar-visible");

  // Keys pressed inside the page go to the iframe, not to the dialog around
  // it, so pass Escape up to close the dialog.
  document.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && window.parent !== window) {
      window.parent.postMessage({ type: DIALOG_CLOSE_MESSAGE }, location.origin);
    }
  });
}

try {
  markPageInDialog();
  initializeCalloutCards();
  initializeStepCards();
  initializeCardHeaders();
  initializeDialogLinks();
} catch (error) {
  console.error("Step cards could not be initialized.", error);
}
