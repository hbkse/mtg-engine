use crate::helpers::*;
use crate::ids::CRAMPED_VENTS_ACCESS_MAZE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cramped Vents // Access Maze
// Cramped Vents: When you unlock this door, this Room deals 6 damage to target creature an opponent controls. You gain life equal to the excess damage dealt this way.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Access Maze: Once during each of your turns, you may cast a spell from your hand by paying life equal to its mana value rather than paying its mana cost.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = CRAMPED_VENTS_ACCESS_MAZE;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Cramped Vents", "{3}{B}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![TargetSpec::creature().opponent_controls()],
                    Effect::seq(vec![
                        Effect::damage(6, 0).named("damaged"),
                        Effect::GainLife {
                            player: PlayerRef::Controller,
                            amount: Amount::excess_named("damaged"),
                        },
                    ]),
                )
                .with_text("When you unlock this door, this Room deals 6 damage to target creature an opponent controls. You gain life equal to the excess damage dealt this way."),
            ),
        CardDefinition::enchantment(id, "Access Maze", "{5}{B}{B}")
            .with_subtypes(&["Room"])
            // Rule 118.9: an alternative cost, paid with life alone (X is 0,
            // 107.3); "this" in it is the spell.
            .with_ability(Ability::as_long_as(
                Condition::YourTurn,
                StaticAbility::SpellAlternativeCost { as_though_flash: false,
                    spells: ObjectFilter::card_in_hand(),
                    cost: ManaCost::default(),
                    once_each_turn: true,
                    casters: Who::You,
                    x_is: None,
                    other: vec![Cost::PayLifeAmount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::ManaValue,
                    })],
                },
            )),
    )
}
