use crate::ids::ARMED_WITH_PROOF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Armed with Proof: When this enchantment enters, investigate twice. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Clues you control are Equipment in addition to their other types and have "Equipped creature gets +2/+0" and equip {2}.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARMED_WITH_PROOF, "Armed with Proof", "{2}{W}")
        .with_ability(
            Ability::when_enters(Effect::investigate_by(
                PlayerRef::Controller,
                Amount::Fixed(2),
            ))
            .with_text("When this enchantment enters, investigate twice."),
        )
        .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
            filter: ObjectFilter::permanent().subtype("Clue").you_control(),
            changes: CharacteristicChanges {
                add_subtypes: vec!["Equipment".into()],
                add_abilities: vec![
                    Ability::anthem(ObjectFilter::attached(), 2, 0),
                    Ability::equip("{2}"),
                ],
                ..Default::default()
            },
        }))
}
