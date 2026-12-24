use crate::ids::WALL_OF_PUTRID_FLESH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Wall of Putrid Flesh: Defender
// Protection from white
// Prevent all damage that would be dealt to this creature by enchanted creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WALL_OF_PUTRID_FLESH,
        "Wall of Putrid Flesh",
        "{2}{B}",
        &["Wall"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::White),
    ))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: Some(ObjectFilter::creature().enchanted(true)),
        to_player: None,
        amount: Default::default(),
    }))
}
