use crate::ids::SLAYERS_CLEAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Slayer's Cleaver: Equipped creature gets +3/+1 and must be blocked by an Eldrazi if able.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SLAYERS_CLEAVER, "Slayer's Cleaver", "{3}", "{4}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(1),
        }))
        // Rule 509.1c: a requirement on Eldrazi only.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::MustBeBlockedByIfAble(
                ObjectFilter::permanent().subtype("Eldrazi"),
            ),
        }))
}
