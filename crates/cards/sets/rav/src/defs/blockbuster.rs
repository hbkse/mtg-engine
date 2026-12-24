use crate::helpers::*;
use crate::ids::BLOCKBUSTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Blockbuster: {1}{R}, Sacrifice this enchantment: It deals 3 damage to each tapped creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BLOCKBUSTER, "Blockbuster", "{3}{R}{R}").with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::SacrificeThis],
            vec![],
            // Rule 120.3: all at once.
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (
                        DamageTo::Each(ObjectFilter::creature().tapped(true)),
                        Amount::Fixed(3),
                    ),
                    (DamageTo::Players(PlayerRef::EachPlayer), Amount::Fixed(3)),
                ],
            ),
        )
        .with_text("{1}{R}, Sacrifice this enchantment: It deals 3 damage to each tapped creature and each player."),
    )
}
