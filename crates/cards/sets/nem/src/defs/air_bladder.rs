use crate::ids::AIR_BLADDER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Air Bladder: Enchant creature
// Enchanted creature has flying.
// Enchanted creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::aura(AIR_BLADDER, "Air Bladder", "{U}", ObjectFilter::creature())
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
        }))
}
