use crate::ids::DEMONIC_EMBRACE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::target::ObjectFilter;

// Demonic Embrace: Enchant creature
// Enchanted creature gets +3/+1, has flying, and is a Demon in addition to its other types.
// You may cast this card from your graveyard by paying 3 life and discarding a card in addition to paying its other costs.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        DEMONIC_EMBRACE,
        "Demonic Embrace",
        "{1}{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: ObjectFilter::attached(),
        changes: CharacteristicChanges {
            add_subtypes: vec!["Demon".into()],
            ..Default::default()
        },
    }))
    .with_ability(Ability::CastFromGraveyardWithCosts(vec![
        Cost::PayLife(3),
        Cost::DiscardCard,
    ]))
}
