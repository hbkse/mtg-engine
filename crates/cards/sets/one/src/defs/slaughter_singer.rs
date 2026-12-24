use crate::helpers::*;
use crate::ids::SLAUGHTER_SINGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Slaughter Singer: Toxic 2 (Players dealt combat damage by this creature also get two poison counters.)
// Whenever another creature you control with toxic attacks, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLAUGHTER_SINGER,
        "Slaughter Singer",
        "{G}{W}",
        &["Phyrexian", "Cleric"],
        2,
        2,
    )
    .with_ability(Ability::toxic(2))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control().with_toxic().other()),
            vec![],
            Effect::pump(Objects::Triggering, 1, 1),
        )
        .with_text("Whenever another creature you control with toxic attacks, it gets +1/+1 until end of turn."),
    )
}
