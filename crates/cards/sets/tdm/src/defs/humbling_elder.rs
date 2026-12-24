use crate::helpers::*;
use crate::ids::HUMBLING_ELDER;
use mtg_engine_core::ability::{Ability, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Humbling Elder: Flash
// When this creature enters, target creature an opponent controls gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUMBLING_ELDER, "Humbling Elder", "{U}", &["Human", "Monk"], 1, 2)
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::pump(0, -2, 0),
            )
            .with_text("When this creature enters, target creature an opponent controls gets -2/-0 until end of turn."),
        )
}
