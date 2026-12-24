use crate::helpers::*;
use crate::ids::MUTANT_TOWN_MUSICIANS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mutant Town Musicians: Trample
// Alliance — Whenever another creature you control enters, this creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUTANT_TOWN_MUSICIANS,
        "Mutant Town Musicians",
        "{2}{R}",
        &["Mutant", "Bard", "Performer"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::pump_self(1, 0))
            .with_text("Alliance — Whenever another creature you control enters, this creature gets +1/+0 until end of turn."),
    )
}
