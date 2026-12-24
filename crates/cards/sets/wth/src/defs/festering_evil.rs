use crate::helpers::*;
use crate::ids::FESTERING_EVIL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Festering Evil: At the beginning of your upkeep, this enchantment deals 1 damage to each creature and each player.
// {B}{B}, Sacrifice this enchantment: It deals 3 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FESTERING_EVIL, "Festering Evil", "{3}{B}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::damage_at_once(
                    Objects::This,
                    vec![
                        (DamageTo::Each(ObjectFilter::creature()), Amount::Fixed(1)),
                        (DamageTo::Players(PlayerRef::EachPlayer), Amount::Fixed(1)),
                    ],
                ),
            )
            .with_text("At the beginning of your upkeep, this enchantment deals 1 damage to each creature and each player."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{B}{B}"), Cost::SacrificeThis],
                vec![],
                Effect::damage_at_once(
                    Objects::This,
                    vec![
                        (DamageTo::Each(ObjectFilter::creature()), Amount::Fixed(3)),
                        (DamageTo::Players(PlayerRef::EachPlayer), Amount::Fixed(3)),
                    ],
                ),
            )
            .with_text("{B}{B}, Sacrifice this enchantment: It deals 3 damage to each creature and each player."),
        )
}
