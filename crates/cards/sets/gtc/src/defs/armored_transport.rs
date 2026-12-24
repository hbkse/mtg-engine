use crate::ids::ARMORED_TRANSPORT;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Armored Transport: Prevent all combat damage that would be dealt to this creature by creatures blocking it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMORED_TRANSPORT,
        "Armored Transport",
        "{3}",
        &["Construct"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: Some(true),
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: Some(ObjectFilter::creature().blocking(ObjectFilter::attached_self())),
        amount: Default::default(),
        then: None,
    }))
}
