use crate::helpers::*;
use crate::ids::AMBUSH_GIGAPEDE;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Ambush Gigapede: Flash
// When this creature enters, target creature an opponent controls gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AMBUSH_GIGAPEDE, "Ambush Gigapede", "{4}{B}{B}", &["Insect"], 6, 2)
        .with_keywords(&[Flash])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::pump(0, -2, -2),
            )
            .with_text("When this creature enters, target creature an opponent controls gets -2/-2 until end of turn."),
        )
}
