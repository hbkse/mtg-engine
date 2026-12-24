use crate::ids::REALMWRIGHT;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Realmwright: As this creature enters, choose a basic land type.
// Lands you control are the chosen type in addition to their other types.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REALMWRIGHT,
        "Realmwright",
        "{U}",
        &["Vedalken", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::BasicLandType))
    // Rules 305.7 / 305.6: the chosen basic land type, in addition.
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
        changes: CharacteristicChanges {
            add_chosen_type: true,
            ..Default::default()
        },
    }))
}
