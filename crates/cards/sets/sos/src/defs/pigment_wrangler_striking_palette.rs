use crate::helpers::*;
use crate::ids::PIGMENT_WRANGLER_STRIKING_PALETTE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Pigment Wrangler: Flying
// This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Striking Palette: When you next cast an instant or sorcery spell this turn, copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIGMENT_WRANGLER_STRIKING_PALETTE,
        "Pigment Wrangler",
        "{4}{R}",
        &["Orc", "Sorcerer"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(PIGMENT_WRANGLER_STRIKING_PALETTE, "Striking Palette", "{R}")
            .spell(
                vec![],
                Effect::Delayed {
                    at: DelayedAt::YouNextCast(instant_or_sorcery_spell()),
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                    targets: vec![],
                    this_turn: false,
                },
            ),
    )
}
