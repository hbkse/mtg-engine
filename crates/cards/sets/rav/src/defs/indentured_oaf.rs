use crate::ids::INDENTURED_OAF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Indentured Oaf: Prevent all damage that this creature would deal to red creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDENTURED_OAF,
        "Indentured Oaf",
        "{3}{R}",
        &["Ogre", "Warrior"],
        4,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::creature().color(Color::Red)),
        to_player: None,
        from: Some(ObjectFilter::attached_self()),
        amount: Default::default(),
        then: None,
    }))
}
