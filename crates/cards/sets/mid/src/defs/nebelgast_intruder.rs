use crate::helpers::*;
use crate::ids::NEBELGAST_INTRUDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Nebelgast Intruder: Flash
// Flying
// When this creature enters, up to one target creature an opponent controls gets -2/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NEBELGAST_INTRUDER, "Nebelgast Intruder", "{2}{U}", &["Spirit"], 2, 1)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature()).optional()],
                Effect::pump(0, -2, 0),
            )
            .with_text("When this creature enters, up to one target creature an opponent controls gets -2/-0 until end of turn."),
        )
}
