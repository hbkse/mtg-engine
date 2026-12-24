use crate::ids::MIGHTSTONES_ANIMATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ObjectFilter;

// Mightstone's Animation: Enchant artifact
// When this Aura enters, draw a card.
// Enchanted artifact is a creature with base power and toughness 4/4 in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        MIGHTSTONES_ANIMATION,
        "Mightstone's Animation",
        "{3}{U}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Creature],
            set_base_pt: Some((4, 4)),
            ..Default::default()
        },
    }))
}
