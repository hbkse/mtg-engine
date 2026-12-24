use crate::helpers::*;
use crate::ids::SUNPEARL_KIRIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sunpearl Kirin: Flash
// Flying
// When this creature enters, return up to one other target nonland permanent you control to its owner's hand. If it was a token, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SUNPEARL_KIRIN, "Sunpearl Kirin", "{1}{W}", &["Kirin"], 2, 1)
        .with_keywords(&[Keyword::Flash, Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(nonland_permanent().you_control().other()).optional()],
                Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)),
                    // A token returned to hand ceased to exist: its last
                    // known information.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().token(true),
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("When this creature enters, return up to one other target nonland permanent you control to its owner's hand. If it was a token, draw a card."),
        )
}
