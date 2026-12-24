use crate::helpers::*;
use crate::ids::ISLAND_FISH_JASCONIUS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Island Fish Jasconius: This creature doesn't untap during your untap step.
// At the beginning of your upkeep, you may pay {U}{U}{U}. If you do, untap this creature.
// This creature can't attack unless defending player controls an Island.
// When you control no Islands, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ISLAND_FISH_JASCONIUS,
        "Island Fish Jasconius",
        "{4}{U}{U}{U}",
        &["Fish"],
        6,
        8,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{U}{U}{U}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Untap(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your upkeep, you may pay {U}{U}{U}. If you do, untap this creature."),
    )
    // Rule 508.1c.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::cant_attack_unless_defending_player_controls(
            ObjectFilter::permanent().subtype("Island"),
        ),
    }))
    .with_ability(
        // Rule 603.8: a state trigger.
        Ability::triggered(
            Trigger::State(Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent().subtype("Island").you_control(),
            )))),
            vec![],
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        )
        .with_text("When you control no Islands, sacrifice this creature."),
    )
}
