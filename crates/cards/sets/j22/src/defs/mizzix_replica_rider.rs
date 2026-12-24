use crate::helpers::*;
use crate::ids::MIZZIX_REPLICA_RIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Mizzix, Replica Rider: Flying
// Whenever you cast a spell from anywhere other than your hand, you may pay {1}{U/R}. If you do, copy that spell and you may choose new targets for the copy. If the copy is a permanent spell, it gains haste and "At the beginning of your end step, sacrifice this permanent." (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIZZIX_REPLICA_RIDER, "Mizzix, Replica Rider", "{4}{R}", &["Goblin", "Wizard"], 4, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().not_cast_from_hand()),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana { mana: cost("{1}{U/R}"), life: 0 },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::copy_spell(Objects::Triggering).named("copied"),
                    // No duration: the copy keeps them as the token it
                    // becomes (rules 707.10f, 400.7a).
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("copied"),
                            filter: ObjectFilter::spell().any_type(&CardType::PERMANENT_TYPES),
                        },
                        Effect::seq(vec![
                            Effect::Continuous {
                                what: Objects::named("copied"),
                                kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Keyword(Keyword::Haste))),
                                until_end_of_turn: false,
                            },
                            Effect::Continuous {
                                what: Objects::named("copied"),
                                kind: ContinuousEffectKind::GainAbility(Box::new(
                                    Ability::triggered(
                                        Trigger::your_end_step(),
                                        vec![],
                                        Effect::sacrifice(Objects::This),
                                    )
                                    .with_text("At the beginning of your end step, sacrifice this permanent."),
                                )),
                                until_end_of_turn: false,
                            },
                        ]),
                    ),
                ]))),
                otherwise: None,
            },
        ).with_text("Whenever you cast a spell from anywhere other than your hand, you may pay {1}{U/R}. If you do, copy that spell and you may choose new targets for the copy. If the copy is a permanent spell, it gains haste and \"At the beginning of your end step, sacrifice this permanent.\""))
}
