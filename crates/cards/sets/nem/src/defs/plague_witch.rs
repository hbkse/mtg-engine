use crate::helpers::*;
use crate::ids::PLAGUE_WITCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Plague Witch: {B}, {T}, Discard a card: Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLAGUE_WITCH,
        "Plague Witch",
        "{1}{B}",
        &["Elf", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            Effect::pump(0, -1, -1),
        )
        .with_text("{B}, {T}, Discard a card: Target creature gets -1/-1 until end of turn."),
    )
}
