use crate::ids::SPARK_SPRAY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spark Spray: Spark Spray deals 1 damage to any target.
// Cycling {R} ({R}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPARK_SPRAY, "Spark Spray", "{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(1, 0))
        .with_ability(Ability::cycling("{R}"))
}
