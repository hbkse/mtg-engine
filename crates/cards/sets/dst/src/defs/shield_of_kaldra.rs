use crate::helpers::*;
use crate::ids::SHIELD_OF_KALDRA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Shield of Kaldra: Equipment named Sword of Kaldra, Shield of Kaldra, and Helm of Kaldra have indestructible.
// Equipped creature has indestructible. (Damage and effects that say "destroy" don't destroy it.)
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHIELD_OF_KALDRA, "Shield of Kaldra", "{4}")
        .with_subtypes(&["Equipment"])
        .legendary()
        .with_ability(Ability::equip("{4}"))
        .with_ability(Ability::grant(
            equipment().any_of(vec![
                equipment().named("Sword of Kaldra"),
                equipment().named("Shield of Kaldra"),
                equipment().named("Helm of Kaldra"),
            ]),
            Keyword::Indestructible,
        ))
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::Indestructible,
        ))
}
