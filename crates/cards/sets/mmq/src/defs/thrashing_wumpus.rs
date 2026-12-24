use crate::helpers::*;
use crate::ids::THRASHING_WUMPUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Thrashing Wumpus: {B}: This creature deals 1 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THRASHING_WUMPUS,
        "Thrashing Wumpus",
        "{3}{B}{B}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            // Rule 120.4d: one instruction, all at once.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature()),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("{B}: This creature deals 1 damage to each creature and each player."),
    )
}
