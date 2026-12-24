use crate::ids::THUNDER_MAGIC;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Thunder Magic: Tiered (Choose one additional cost.)
// • Thunder — {0} — Thunder Magic deals 2 damage to target creature.
// • Thundara — {3} — Thunder Magic deals 4 damage to target creature.
// • Thundaga — {5}{R} — Thunder Magic deals 8 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THUNDER_MAGIC, "Thunder Magic", "{R}").tiered(vec![
        ("{0}", vec![TargetSpec::creature()], Effect::damage(2, 0)),
        ("{3}", vec![TargetSpec::creature()], Effect::damage(4, 0)),
        ("{5}{R}", vec![TargetSpec::creature()], Effect::damage(8, 0)),
    ])
}
