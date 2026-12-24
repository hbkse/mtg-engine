use crate::helpers::*;
use crate::ids::THE_SPEAR_OF_LEONIDAS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// The Spear of Leonidas: Whenever equipped creature attacks, choose one —
// • Bull Rush — It gains double strike until end of turn.
// • Summon — Create Phobos, a legendary 3/2 red Horse creature token.
// • Revelation — Discard two cards, then draw two cards.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        THE_SPEAR_OF_LEONIDAS,
        "The Spear of Leonidas",
        "{2}{R}",
        "{2}",
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::attacks(ObjectFilter::attached()),
            None,
            vec![
                (
                    vec![],
                    // Rule 608.2k: the creature that attacked, whatever the
                    // Spear is attached to by then.
                    Effect::gain_keyword(Objects::Triggering, Keyword::DoubleStrike),
                ),
                (
                    vec![],
                    Effect::create_tokens(token("acr", token_ids::PHOBOS), 1),
                ),
                (vec![], Effect::seq(vec![discard(2), Effect::draw(2)])),
            ],
            false,
        )
        .with_text("Whenever equipped creature attacks, choose one —\n• Bull Rush — It gains double strike until end of turn.\n• Summon — Create Phobos, a legendary 3/2 red Horse creature token.\n• Revelation — Discard two cards, then draw two cards."),
    )
}
