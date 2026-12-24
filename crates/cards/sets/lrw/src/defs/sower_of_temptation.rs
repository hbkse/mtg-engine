use crate::ids::SOWER_OF_TEMPTATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sower of Temptation: Flying
// When this creature enters, gain control of target creature for as long as this creature remains on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOWER_OF_TEMPTATION,
        "Sower of Temptation",
        "{2}{U}{U}",
        &["Faerie", "Wizard"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("When this creature enters, gain control of target creature for as long as this creature remains on the battlefield."),
    )
}
