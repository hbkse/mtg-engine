use crate::ids::WILDFIRE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Wildfire: Each player sacrifices four lands of their choice. Wildfire deals 4 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WILDFIRE, "Wildfire", "{4}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::permanent().with_type(Land),
                count: Amount::Fixed(4),
            },
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(4),
            },
        ]),
    )
}
