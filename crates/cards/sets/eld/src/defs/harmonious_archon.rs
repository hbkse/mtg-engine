use crate::helpers::*;
use crate::ids::HARMONIOUS_ARCHON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Harmonious Archon: Flying
// Non-Archon creatures have base power and toughness 3/3.
// When this creature enters, create two 1/1 white Human creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARMONIOUS_ARCHON,
        "Harmonious Archon",
        "{4}{W}{W}",
        &["Archon"],
        4,
        5,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        // Rule 613.4b: a base power and toughness setting, whoever
        // controls the creature.
        filter: ObjectFilter::creature().not_subtype("Archon"),
        changes: CharacteristicChanges {
            set_base_pt: Some((3, 3)),
            ..Default::default()
        },
    }))
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("eld", token_ids::HUMAN_1_1_WHITE),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 white Human creature tokens."),
    )
}
