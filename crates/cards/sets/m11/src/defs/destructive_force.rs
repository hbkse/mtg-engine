use crate::ids::DESTRUCTIVE_FORCE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Destructive Force: Each player sacrifices five lands of their choice. Destructive Force deals 5 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DESTRUCTIVE_FORCE, "Destructive Force", "{5}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::permanent().with_type(Land),
                count: Amount::Fixed(5),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(5),
            },
        ]),
    )
}
