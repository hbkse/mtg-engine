use crate::ids::SLAGSTORM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Slagstorm: Choose one — Slagstorm deals 3 damage to each creature; or Slagstorm deals 3 damage to each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SLAGSTORM, "Slagstorm", "{1}{R}{R}").modal(vec![
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(3),
            },
        ),
        (
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::EachPlayer),
                amount: Amount::Fixed(3),
            },
        ),
    ])
}
