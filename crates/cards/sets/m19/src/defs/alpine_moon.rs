use crate::helpers::*;
use crate::ids::ALPINE_MOON;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Alpine Moon: As this enchantment enters, choose a nonbasic land card name.
// Lands your opponents control with the chosen name lose all land types and abilities, and they gain "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ALPINE_MOON, "Alpine Moon", "{R}")
        .with_ability(Ability::as_enters_choose(
            EnterChoiceKind::NonbasicLandCardName,
        ))
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .opponent_controls()
                .chosen_name(),
            changes: CharacteristicChanges {
                lose_all_land_types: true,
                lose_all_abilities: true,
                add_abilities: vec![Ability::tap_for_mana_of_choice(&all_colors())],
                ..Default::default()
            },
        }))
}
