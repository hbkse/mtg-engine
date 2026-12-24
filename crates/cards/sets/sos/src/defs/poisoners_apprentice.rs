use crate::helpers::*;
use crate::ids::POISONERS_APPRENTICE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Poisoner's Apprentice: Infusion — When this creature enters, target creature an opponent controls gets -4/-4 until end of turn if you gained life this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(POISONERS_APPRENTICE, "Poisoner's Apprentice", "{2}{B}", &["Orc", "Warlock"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::when(gained_life_this_turn(), Effect::pump(0, -4, -4)),
            )
            .with_text("Infusion — When this creature enters, target creature an opponent controls gets -4/-4 until end of turn if you gained life this turn."),
        )
}
