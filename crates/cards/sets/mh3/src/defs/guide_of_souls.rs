use crate::helpers::*;
use crate::ids::GUIDE_OF_SOULS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Guide of Souls: Whenever another creature you control enters, you gain 1 life and get {E} (an energy counter).
// Whenever you attack, you may pay {E}{E}{E}. When you do, put two +1/+1 counters and a flying counter on target attacking creature. It becomes an Angel in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUIDE_OF_SOULS, "Guide of Souls", "{W}", &["Human", "Cleric"], 1, 2)
        .with_ability(
            Ability::triggered(
                another_creature_enters(),
                vec![],
                Effect::seq(vec![
                    Effect::gain_life(1),
                    Effect::energy(PlayerRef::Controller, 1),
                ]),
            )
            .with_text("Whenever another creature you control enters, you gain 1 life and get {E} (an energy counter)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy {
                        amount: Amount::Fixed(3),
                    },
                    // Rule 603.12: a reflexive triggered ability.
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(ObjectFilter::creature().attacking())],
                        effect: Box::new(Effect::seq(vec![
                            plus_one(Objects::Target(0), 2),
                            put_counters(Objects::Target(0), named("flying"), 1),
                            // Rules 205.1b, 611.2a: in addition to its other
                            // types, with no duration.
                            Effect::Continuous {
                                what: Objects::Target(0),
                                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                                    add_subtypes: vec!["Angel".to_string()],
                                    ..Default::default()
                                }),
                                until_end_of_turn: false,
                            },
                        ])),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever you attack, you may pay {E}{E}{E}. When you do, put two +1/+1 counters and a flying counter on target attacking creature. It becomes an Angel in addition to its other types."),
        )
}
