use crate::ids::WARDEN_OF_THE_WALL;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Warden of the Wall: This artifact enters tapped.
// {T}: Add {C}.
// During turns other than yours, this artifact is a 2/3 Gargoyle artifact creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WARDEN_OF_THE_WALL, "Warden of the Wall", "{3}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::YourTurn)),
            StaticAbility::SetCharacteristics {
                filter: ObjectFilter::attached_self(),
                changes: CharacteristicChanges {
                    add_types: vec![CardType::Creature],
                    add_subtypes: vec!["Gargoyle".to_string()],
                    set_base_pt: Some((2, 3)),
                    add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                    ..Default::default()
                },
            },
        ))
}
