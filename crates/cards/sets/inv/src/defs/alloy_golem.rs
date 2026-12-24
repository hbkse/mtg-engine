use crate::ids::ALLOY_GOLEM;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Alloy Golem: As this creature enters, choose a color.
// This creature is the chosen color. (It's still an artifact.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALLOY_GOLEM, "Alloy Golem", "{6}", &["Golem"], 4, 4)
        .also_type(CardType::Artifact)
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        // Rules 105.3, 613.1e.
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::attached_self(),
            changes: CharacteristicChanges {
                set_chosen_color: true,
                ..Default::default()
            },
        }))
}
