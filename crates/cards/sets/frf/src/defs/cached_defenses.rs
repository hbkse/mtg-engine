use crate::ids::CACHED_DEFENSES;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cached Defenses: Bolster 3. (Choose a creature with the least toughness among creatures you control and put three +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CACHED_DEFENSES, "Cached Defenses", "{2}{G}")
        .spell(vec![], Effect::bolster(Amount::Fixed(3)))
}
