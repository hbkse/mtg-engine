use crate::ids::DROMOKAS_GIFT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Dromoka's Gift: Bolster 4. (Choose a creature with the least toughness among creatures you control and put four +1/+1 counters on it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DROMOKAS_GIFT, "Dromoka's Gift", "{4}{G}")
        .spell(vec![], Effect::bolster(Amount::Fixed(4)))
}
