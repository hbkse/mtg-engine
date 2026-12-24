use crate::ids::ERHNAM_DJINN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Erhnam Djinn: At the beginning of your upkeep, target non-Wall creature an opponent controls gains forestwalk until your next upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ERHNAM_DJINN, "Erhnam Djinn", "{3}{G}", &["Djinn"], 4, 5).with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .not_subtype("Wall")
                    .opponent_controls(),
            )],
            Effect::ForAsLongAs {
                condition: ForAsLongAs::UntilYourNextUpkeep,
                effect: Box::new(Effect::gain_keyword(
                    Objects::Target(0),
                    Keyword::Forestwalk,
                )),
            },
        )
        .with_text("At the beginning of your upkeep, target non-Wall creature an opponent controls gains forestwalk until your next upkeep."),
    )
}
