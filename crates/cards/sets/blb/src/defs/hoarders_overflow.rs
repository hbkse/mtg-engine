use crate::helpers::*;
use crate::ids::HOARDERS_OVERFLOW;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Hoarder's Overflow: When this enchantment enters and whenever you expend 4, put a stash counter on it. (You expend 4 as you spend your fourth total mana to cast spells during a turn.)
// {1}{R}, Sacrifice this enchantment: Discard your hand, then draw cards equal to the number of stash counters on this enchantment.
pub fn card() -> CardDefinition {
    // Rule 608.2h: the counters on it as it was sacrificed to pay the cost.
    let stash = Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("stash")),
    };
    CardDefinition::enchantment(HOARDERS_OVERFLOW, "Hoarder's Overflow", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::expend(Who::You, 4)]),
                vec![],
                put_counters(Objects::This, named("stash"), 1),
            )
            .with_text("When this enchantment enters and whenever you expend 4, put a stash counter on it."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: stash,
                    },
                ]),
            )
            .with_text("{1}{R}, Sacrifice this enchantment: Discard your hand, then draw cards equal to the number of stash counters on this enchantment."),
        )
}
