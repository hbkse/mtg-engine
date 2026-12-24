use crate::helpers::*;
use crate::ids::SPINED_TYRRANAX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Spined Tyrranax: At the beginning of combat on your turn, you may pay {2}{G}. When you do, put a +1/+1 counter on target creature. That creature gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPINED_TYRRANAX,
        "Spined Tyrranax",
        "{4}{G}",
        &["Dinosaur", "Beast"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{2}{G}"),
                    life: 0,
                },
                then: Some(Box::new(
                    // Rule 603.12: a reflexive trigger, its targets chosen as it triggers.
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature()],
                        effect: Box::new(Effect::seq(vec![
                            plus_counter(0),
                            Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                        ])),
                    },
                )),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {2}{G}. When you do, put a +1/+1 counter on target creature. That creature gains trample until end of turn."),
    )
}
