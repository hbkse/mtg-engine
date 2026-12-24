use crate::ids::THE_FIRE_NATION_DRILL;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Fire Nation Drill: Trample
// When The Fire Nation Drill enters, you may tap it. When you do, destroy target creature with power 4 or less.
// {1}: Permanents your opponents control lose hexproof and indestructible until end of turn.
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_FIRE_NATION_DRILL, "The Fire Nation Drill", "{2}{B}{B}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(6, 3)
        .with_keywords(&[Trample])
        .with_ability(
            // "You may tap it" can be done only while it's untapped (rule
            // 701.26a); rule 603.12: "when you do" is a reflexive trigger.
            Ability::when_enters(Effect::when(
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().tapped(false),
                },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::Tap(Objects::This),
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(
                                ObjectFilter::creature().max_power(4),
                            )],
                            effect: Box::new(Effect::Destroy(Objects::Target(0))),
                        },
                    ])),
                },
            ))
            .with_text("When The Fire Nation Drill enters, you may tap it. When you do, destroy target creature with power 4 or less."),
        )
        .with_ability(
            // Rule 611.2c: the permanents affected are fixed as it resolves.
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{1}").unwrap())],
                vec![],
                Effect::Continuous {
                    what: Objects::Matching(ObjectFilter::permanent().opponent_controls()),
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Hexproof, Indestructible],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("{1}: Permanents your opponents control lose hexproof and indestructible until end of turn."),
        )
        .with_ability(Ability::crew(2))
}
