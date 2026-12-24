use crate::helpers::*;
use crate::ids::GURMAG_RAKSHASA;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Gurmag Rakshasa: Menace
// When this creature enters, target creature an opponent controls gets -2/-2 until end of turn and target creature you control gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GURMAG_RAKSHASA, "Gurmag Rakshasa", "{4}{B}{B}", &["Demon"], 5, 5)
        .with_keywords(&[Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::object(opponents_creature()),
                    TargetSpec::object(creatures_you_control()),
                ],
                Effect::seq(vec![Effect::pump(0, -2, -2), Effect::pump(1, 2, 2)]),
            )
            .with_text("When this creature enters, target creature an opponent controls gets -2/-2 until end of turn and target creature you control gets +2/+2 until end of turn."),
        )
}
