use crate::helpers::*;
use crate::ids::EMERIA_SHEPHERD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emeria Shepherd: Flying
// Landfall — Whenever a land you control enters, you may return target nonland permanent card from your graveyard to your hand. If that land is a Plains, you may return that nonland permanent card to the battlefield instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMERIA_SHEPHERD, "Emeria Shepherd", "{5}{W}{W}", &["Angel"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                landfall(),
                vec![TargetSpec::object(nonland_permanent_card_in_your_graveyard())],
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::permanent().subtype("Plains"),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::ChoiceOf(vec![
                            Effect::put_onto_battlefield(Objects::Target(0)),
                            Effect::ReturnToHand(Objects::Target(0)),
                        ])),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                    },
                ),
            )
            .with_text("Landfall — Whenever a land you control enters, you may return target nonland permanent card from your graveyard to your hand. If that land is a Plains, you may return that nonland permanent card to the battlefield instead."),
        )
}
