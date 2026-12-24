use crate::ids::FIRE_MAGIC;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fire Magic: Tiered (Choose one additional cost.)
// • Fire — {0} — Fire Magic deals 1 damage to each creature.
// • Fira — {2} — Fire Magic deals 2 damage to each creature.
// • Firaga — {5} — Fire Magic deals 3 damage to each creature.
pub fn card() -> CardDefinition {
    let each_creature = |n| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Each(ObjectFilter::creature()),
        amount: Amount::Fixed(n),
    };
    CardDefinition::instant(FIRE_MAGIC, "Fire Magic", "{R}").tiered(vec![
        ("{0}", vec![], each_creature(1)),
        ("{2}", vec![], each_creature(2)),
        ("{5}", vec![], each_creature(3)),
    ])
}
