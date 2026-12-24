use crate::helpers::*;
use crate::ids::PYROCLAST_CONSUL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Pyroclast Consul: Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, this creature deals 2 damage to each creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PYROCLAST_CONSUL, "Pyroclast Consul", "{3}{R}{R}", &["Elemental", "Shaman"], 3, 3)
        .with_ability(kinship(
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature()),
                amount: Amount::Fixed(2),
            },
            "Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it shares a creature type with this creature, you may reveal it. If you do, this creature deals 2 damage to each creature.",
        ))
}
