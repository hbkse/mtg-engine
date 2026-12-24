use crate::helpers::*;
use crate::ids::WILLOW_GEIST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Willow Geist: Trample
// Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature.
// When this creature dies, you gain life equal to its power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILLOW_GEIST, "Willow Geist", "{G}", &["Treefolk", "Spirit"], 1, 1)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                cards_leave_your_graveyard(),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("Whenever one or more cards leave your graveyard, put a +1/+1 counter on this creature."),
        )
        .with_ability(
            Ability::when_dies(Effect::GainLife {
                player: PlayerRef::Controller,
                // Rule 608.2h: its power as it last existed.
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            })
            .with_text("When this creature dies, you gain life equal to its power."),
        )
}
