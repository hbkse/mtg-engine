use crate::helpers::*;
use crate::ids::SORIN_IMPERIOUS_BLOODLORD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, ResolutionCost,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sorin, Imperious Bloodlord: +1: Target creature you control gains deathtouch and lifelink until end of turn. If it's a Vampire, put a +1/+1 counter on it.
// +1: You may sacrifice a Vampire. When you do, Sorin deals 3 damage to any target and you gain 3 life.
// −3: You may put a Vampire creature card from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        SORIN_IMPERIOUS_BLOODLORD,
        "Sorin, Imperious Bloodlord",
        "{2}{B}",
        "Sorin",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent().subtype("Vampire"),
                    },
                    plus_counter(0),
                ),
            ]),
        )
        .with_text("+1: Target creature you control gains deathtouch and lifelink until end of turn. If it's a Vampire, put a +1/+1 counter on it."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            // Rule 603.12: a reflexive trigger, reached only if the
            // sacrifice happened.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().subtype("Vampire").you_control(),
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::any_target()],
                    effect: Box::new(Effect::seq(vec![
                        Effect::damage(3, 0),
                        Effect::gain_life(3),
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("+1: You may sacrifice a Vampire. When you do, Sorin deals 3 damage to any target and you gain 3 life."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                filter: ObjectFilter::card_in_hand()
                    .with_type(CardType::Creature)
                    .subtype("Vampire"),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("−3: You may put a Vampire creature card from your hand onto the battlefield."),
    )
}
