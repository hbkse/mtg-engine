use crate::ids::TEZZERETS_TOUCH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tezzeret's Touch: Enchant artifact
// Enchanted artifact is a creature with base power and toughness 5/5 in addition to its other types.
// When enchanted artifact is put into a graveyard, return that card to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TEZZERETS_TOUCH,
        "Tezzeret's Touch",
        "{1}{U}{B}",
        ObjectFilter::permanent().with_type(CardType::Artifact),
    )
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_types: vec![CardType::Creature],
            set_base_pt: Some((5, 5)),
            ..Default::default()
        },
    }))
    .with_ability(
        // The artifact is judged as it last existed.
        Ability::triggered(
            Trigger::put_into_graveyard_from(ObjectFilter::attached(), FilterZone::Battlefield),
            vec![],
            Effect::ReturnToHand(Objects::Triggering),
        )
        .with_text("When enchanted artifact is put into a graveyard, return that card to its owner's hand."),
    )
}
