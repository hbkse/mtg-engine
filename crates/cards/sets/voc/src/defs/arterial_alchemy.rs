use crate::helpers::*;
use crate::ids::ARTERIAL_ALCHEMY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Arterial Alchemy: When this enchantment enters, create a Blood token for each opponent you have. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// Blood tokens you control are Equipment in addition to their other types and have "Equipped creature gets +2/+0" and equip {2}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARTERIAL_ALCHEMY, "Arterial Alchemy", "{2}{R}")
        .with_ability(
            Ability::when_enters(create_blood(Amount::CountPlayers {
                players: PlayerRef::EachOpponent,
                condition: Box::new(Condition::All(vec![])),
            }))
            .with_text("When this enchantment enters, create a Blood token for each opponent you have. (It's an artifact with \"{1}, {T}, Discard a card, Sacrifice this token: Draw a card.\")"),
        )
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: blood_tokens_you_control(),
            changes: CharacteristicChanges {
                add_subtypes: strings(&["Equipment"]),
                add_abilities: vec![
                    Ability::anthem(ObjectFilter::attached(), 2, 0),
                    Ability::equip("{2}"),
                ],
                ..Default::default()
            },
        }))
}
