use crate::helpers::*;
use crate::ids::MIND_UNBOUND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Mind Unbound: At the beginning of your upkeep, put a lore counter on this enchantment, then draw a card for each lore counter on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIND_UNBOUND, "Mind Unbound", "{4}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("lore"), 1),
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("lore")),
                    },
                },
            ]),
        )
        .with_text("At the beginning of your upkeep, put a lore counter on this enchantment, then draw a card for each lore counter on this enchantment."),
    )
}
