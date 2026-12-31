use crate::helpers::*;
use crate::ids::GEMCUTTER_BUCCANEER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Gemcutter Buccaneer: Whenever this creature or another Pirate you control enters, create a tapped Treasure token.
// Treasures you control are Equipment in addition to their other types and have "Equipped creature gets +2/+0," equip Pirate {1}, and equip {3}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEMCUTTER_BUCCANEER,
        "Gemcutter Buccaneer",
        "{3}{R}",
        &["Orc", "Pirate", "Artificer"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Pirate").you_control(),
            ])),
            vec![],
            Effect::create_tokens(token("lcc", token_ids::TREASURE), 1).tokens_tapped(),
        )
        .with_text("Whenever this creature or another Pirate you control enters, create a tapped Treasure token."),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::permanent().subtype("Treasure").you_control(),
        changes: CharacteristicChanges {
            add_subtypes: strings(&["Equipment"]),
            add_abilities: vec![
                Ability::anthem(ObjectFilter::attached(), 2, 0),
                Ability::EquipQuality {
                    cost: cost("{1}"),
                    filter: ObjectFilter::permanent().subtype("Pirate"),
                },
                Ability::equip("{3}"),
            ],
            ..CharacteristicChanges::default()
        },
    }))
}
