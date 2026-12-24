use crate::ids::STORMTIDE_LEVIATHAN;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Stormtide Leviathan: Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
// All lands are Islands in addition to their other types.
// Creatures without flying or islandwalk can't attack.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMTIDE_LEVIATHAN,
        "Stormtide Leviathan",
        "{5}{U}{U}{U}",
        &["Leviathan"],
        8,
        8,
    )
    .with_keywords(&[Islandwalk])
    // Rule 305.7: an added basic land type brings its mana ability.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent().with_type(CardType::Land),
        changes: CharacteristicChanges {
            add_subtypes: vec!["Island".to_string()],
            ..Default::default()
        },
    }))
    // Rule 508.1c.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::creature()
            .without_keyword(Flying)
            .without_keyword(Islandwalk),
        restriction: Restriction::CantAttack,
    }))
}
