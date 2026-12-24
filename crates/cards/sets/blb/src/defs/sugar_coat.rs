use crate::helpers::*;
use crate::ids::SUGAR_COAT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Sugar Coat: Flash
// Enchant creature or Food
// Enchanted permanent is a colorless Food artifact with "{2}, {T}, Sacrifice this artifact: You gain 3 life" and loses all other card types and abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SUGAR_COAT,
        "Sugar Coat",
        "{2}{U}",
        ObjectFilter::permanent().any_of(vec![
            ObjectFilter::creature(),
            ObjectFilter::permanent().subtype("Food"),
        ]),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(becomes(CharacteristicChanges {
        set_types: Some(vec![CardType::Artifact]),
        set_subtypes: Some(strings(&["Food"])),
        set_colors: Some(vec![]),
        lose_all_abilities: true,
        add_abilities: vec![food_ability("artifact")],
        ..Default::default()
    }))
}
