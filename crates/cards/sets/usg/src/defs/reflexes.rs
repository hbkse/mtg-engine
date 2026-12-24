use crate::ids::REFLEXES;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Reflexes: Enchant creature (Target a creature as you cast this. This card enters attached to that creature.)
// Enchanted creature has first strike. (It deals combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(REFLEXES, "Reflexes", "{R}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), FirstStrike))
}
