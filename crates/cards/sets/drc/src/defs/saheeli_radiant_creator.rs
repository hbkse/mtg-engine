use crate::helpers::*;
use crate::ids::SAHEELI_RADIANT_CREATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Saheeli, Radiant Creator: Whenever you cast an Artificer or artifact spell, you get {E} (an energy counter).
// At the beginning of combat on your turn, you may pay {E}{E}{E}. When you do, create a token that's a copy of target permanent you control, except it's a 5/5 artifact creature in addition to its other types and has haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAHEELI_RADIANT_CREATOR,
        "Saheeli, Radiant Creator",
        "{1}{G}{U}{R}",
        &["Human", "Artificer"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().any_of(vec![
                ObjectFilter::spell().subtype("Artificer"),
                ObjectFilter::spell().with_type(CardType::Artifact),
            ])),
            vec![],
            Effect::energy(PlayerRef::Controller, 1),
        )
        .with_text("Whenever you cast an Artificer or artifact spell, you get {E} (an energy counter)."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(3),
                },
                // Rule 603.12: the target is chosen once it's paid.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
                    effect: Box::new(Effect::seq(vec![
                        // Rule 707.9b: haste is copiable, part of the copy.
                        token_copy(
                            Objects::Target(0),
                            CopyExceptions {
                                power_toughness: Some((5, 5)),
                                add_types: vec![CardType::Artifact, CardType::Creature],
                                add_abilities: vec![Ability::Keyword(Keyword::Haste)],
                                ..Default::default()
                            },
                        )
                        .named("created"),
                        at_next_end_step(Effect::sacrifice(Objects::named("created"))),
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of combat on your turn, you may pay {E}{E}{E}. When you do, create a token that's a copy of target permanent you control, except it's a 5/5 artifact creature in addition to its other types and has haste. Sacrifice it at the beginning of the next end step."),
    )
}
