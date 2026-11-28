"use strict";

/*
 * Step cards for mdBook.
 *
 * Wraps each numbered "### N." step under a "## Procedure" heading in a
 * <section class="step-card">, which steps.css draws as a card with the step
 * heading as its title bar. A card holds its heading and everything after it,
 * up to the next numbered step or the end of the procedure.
 *
 * The procedure ends at the next h1 or h2, or at the page break mdBook's print
 * page puts between chapters. The print page holds every chapter in one
 * <main>, so without those two stops the last card of a chapter would take in
 * the start of the next one.
 *
 * mdBook renders a page as flat siblings inside <main>, so this only moves
 * existing elements. It can run before or after other scripts that wrap code
 * blocks: moving an element keeps its event listeners.
 */

const PROCEDURE_HEADING_TEXT = "procedure";
const STEP_HEADING_PATTERN = /^\d+\./;
const STEP_CARD_CLASS = "step-card";

function endsProcedure(node) {
  if (node.tagName === "H1" || node.tagName === "H2") {
    return true;
  }

  // mdBook's print page separates chapters with this element. mdBook 0.5.4
  // emits it whatever [output.html.print] page-break is set to.
  return node.tagName === "DIV" && node.style.breakBefore === "page";
}

function isStepHeading(node) {
  return node.tagName === "H3" && STEP_HEADING_PATTERN.test(node.textContent.trim());
}

function initializeStepCards() {
  for (const heading of document.querySelectorAll("main h2")) {
    if (heading.textContent.trim().toLowerCase() !== PROCEDURE_HEADING_TEXT) {
      continue;
    }

    let node = heading.nextElementSibling;
    let card = null;

    while (node && !endsProcedure(node)) {
      const next = node.nextElementSibling;

      if (isStepHeading(node)) {
        card = document.createElement("section");
        card.className = STEP_CARD_CLASS;

        if (node.id) {
          card.setAttribute("aria-labelledby", node.id);
        }

        node.before(card);
      }

      if (card) {
        card.append(node);
      }

      node = next;
    }
  }
}

try {
  initializeStepCards();
} catch (error) {
  console.error("Step cards could not be initialized.", error);
}
