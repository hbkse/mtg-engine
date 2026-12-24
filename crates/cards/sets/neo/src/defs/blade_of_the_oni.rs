use crate::ids::BLADE_OF_THE_ONI;
use mtg_engine_core::ability::{Ability, Keyword::Menace, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Blade of the Oni: Menace
// Equipped creature has base power and toughness 5/5, has menace, and is a black Demon in addition to its other colors and types.
// Reconfigure {2}{B}{B} ({2}{B}{B}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADE_OF_THE_ONI,
        "Blade of the Oni",
        "{1}{B}",
        &["Equipment", "Demon"],
        3,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Menace])
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            set_base_pt: Some((5, 5)),
            add_abilities: vec![Ability::Keyword(Menace)],
            add_colors: vec![Color::Black],
            add_subtypes: vec!["Demon".to_string()],
            ..Default::default()
        },
    }))
    .with_reconfigure("{2}{B}{B}")
}
