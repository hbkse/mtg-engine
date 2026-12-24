use crate::helpers::*;
use crate::ids::SEANCE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Séance: At the beginning of each upkeep, you may exile target creature card from your graveyard. If you do, create a token that's a copy of that card, except it's a Spirit in addition to its other types. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEANCE, "Séance", "{2}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    token_copy(
                        Objects::named("exiled"),
                        CopyExceptions {
                            add_subtypes: vec!["Spirit".into()],
                            ..Default::default()
                        },
                    ).named("created"),
                    // Rule 603.7c: the token, fixed when the delayed trigger is created.
                    at_next_end_step(Effect::exile(Objects::named("created"))),
                ])),
            },
        )
        .with_text("At the beginning of each upkeep, you may exile target creature card from your graveyard. If you do, create a token that's a copy of that card, except it's a Spirit in addition to its other types. Exile it at the beginning of the next end step."),
    )
}
