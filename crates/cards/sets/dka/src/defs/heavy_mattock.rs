use crate::ids::HEAVY_MATTOCK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Heavy Mattock: Equipped creature gets +1/+1.
// As long as equipped creature is a Human, it gets an additional +1/+1.
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HEAVY_MATTOCK, "Heavy Mattock", "{3}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(Ability::anthem(
            ObjectFilter::attached().subtype("Human"),
            1,
            1,
        ))
}
