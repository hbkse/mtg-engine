use crate::helpers::*;
use crate::ids::STALKING_BLOODSUCKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stalking Bloodsucker: Flying
// {1}{B}, Discard a card: This creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STALKING_BLOODSUCKER,
        "Stalking Bloodsucker",
        "{4}{B}{B}",
        &["Vampire"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::DiscardCard],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("{1}{B}, Discard a card: This creature gets +2/+2 until end of turn."),
    )
}
