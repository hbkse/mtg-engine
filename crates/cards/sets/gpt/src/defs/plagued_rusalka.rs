use crate::helpers::*;
use crate::ids::PLAGUED_RUSALKA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Plagued Rusalka: {B}, Sacrifice a creature: Target creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PLAGUED_RUSALKA, "Plagued Rusalka", "{B}", &["Spirit"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![
                    mana("{B}"),
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![TargetSpec::creature()],
                Effect::pump(0, -1, -1),
            )
            .with_text("{B}, Sacrifice a creature: Target creature gets -1/-1 until end of turn."),
        )
}
