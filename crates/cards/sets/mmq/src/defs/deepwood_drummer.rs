use crate::helpers::*;
use crate::ids::DEEPWOOD_DRUMMER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Deepwood Drummer: {G}, {T}, Discard a card: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEEPWOOD_DRUMMER,
        "Deepwood Drummer",
        "{1}{G}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{G}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text("{G}, {T}, Discard a card: Target creature gets +2/+2 until end of turn."),
    )
}
