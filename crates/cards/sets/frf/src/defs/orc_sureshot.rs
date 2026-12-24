use crate::helpers::*;
use crate::ids::ORC_SURESHOT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orc Sureshot: Whenever another creature you control enters, target creature an opponent controls gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORC_SURESHOT, "Orc Sureshot", "{3}{B}", &["Orc", "Archer"], 4, 2)
        .with_ability(
            Ability::triggered(
                another_creature_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                Effect::pump(0, -1, -1),
            )
            .with_text("Whenever another creature you control enters, target creature an opponent controls gets -1/-1 until end of turn."),
        )
}
