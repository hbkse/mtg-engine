use crate::ids::FIRE_TEMPEST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Fire Tempest: Fire Tempest deals 6 damage to each creature and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIRE_TEMPEST, "Fire Tempest", "{5}{R}{R}").spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature()),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::Fixed(6),
        },
    )
}
