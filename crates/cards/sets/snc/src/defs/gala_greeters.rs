use crate::helpers::*;
use crate::ids::GALA_GREETERS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Gala Greeters: Alliance — Whenever another creature you control enters, choose one that hasn't been chosen this turn —
// • Put a +1/+1 counter on this creature.
// • Create a tapped Treasure token.
// • You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALA_GREETERS,
        "Gala Greeters",
        "{1}{G}",
        &["Elf", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered_modal(
            another_creature_enters(),
            None,
            vec![
                (
                    vec![],
                    put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
                ),
                (
                    vec![],
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("snc", token_ids::TREASURE)),
                        count: Amount::Fixed(1),
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    },
                ),
                (vec![], Effect::gain_life(2)),
            ],
            false,
        )
        .modes_once_each_turn()
        .with_text("Alliance — Whenever another creature you control enters, choose one that hasn't been chosen this turn —"),
    )
}
