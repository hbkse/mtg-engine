use crate::helpers::*;
use crate::ids::BREATH_OF_MALFEGOR;
use mtg_engine_core::card::*;

// Breath of Malfegor: Breath of Malfegor deals 5 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREATH_OF_MALFEGOR, "Breath of Malfegor", "{3}{B}{R}")
        .spell(vec![], damage_each_opponent(5))
}
