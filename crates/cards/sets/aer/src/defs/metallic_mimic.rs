use crate::ids::METALLIC_MIMIC;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Metallic Mimic: As this creature enters, choose a creature type.
// This creature is the chosen type in addition to its other types.
// Each other creature you control of the chosen type enters with an additional +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        METALLIC_MIMIC,
        "Metallic Mimic",
        "{2}",
        &["Shapeshifter"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached_self(),
        changes: CharacteristicChanges {
            add_chosen_type: true,
            ..Default::default()
        },
    }))
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::creature().you_control().other().chosen_type(),
        counter: CounterKind::PlusOnePlusOne,
        count: Amount::Fixed(1),
        condition: None,
    }))
}
