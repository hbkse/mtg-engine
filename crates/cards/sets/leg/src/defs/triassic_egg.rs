use crate::helpers::*;
use crate::ids::TRIASSIC_EGG;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Triassic Egg: {3}, {T}: Put a hatchling counter on this artifact.
// Sacrifice this artifact: Choose one. Activate only if there are two or more hatchling counters on this artifact.
// • You may put a creature card from your hand onto the battlefield.
// • Return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TRIASSIC_EGG, "Triassic Egg", "{4}")
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                put_counters(Objects::This, named("hatchling"), 1),
            )
            .with_text("{3}, {T}: Put a hatchling counter on this artifact."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                modes: vec![
                    SpellMode::new(
                        vec![],
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::HandOf(PlayerRef::Controller),
                            filter: ObjectFilter::card_in_hand().with_type(CardType::Creature),
                            min: 0,
                            max: 1,
                            destination: CardDestination::Battlefield,
                            rest: RestDestination::Stay,
                            together: vec![],
                        },
                    ),
                    SpellMode::new(
                        vec![TargetSpec::object(creature_card_in_your_graveyard())],
                        Effect::put_onto_battlefield(Objects::Target(0)),
                    ),
                ],
                condition: Some(Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().with_counters_at_least(named("hatchling"), 2),
                }),
                ..ActivatedAbility::new(vec![Cost::SacrificeThis], vec![], Effect::seq(vec![]))
            })
            .with_text("Sacrifice this artifact: Choose one. Activate only if there are two or more hatchling counters on this artifact."),
        )
}
