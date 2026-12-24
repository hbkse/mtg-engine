use crate::ids::SUBTERRANEAN_SPIRIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Subterranean Spirit: Protection from red
// {T}: This creature deals 1 damage to each creature without flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUBTERRANEAN_SPIRIT,
        "Subterranean Spirit",
        "{3}{R}{R}",
        &["Elemental", "Spirit"],
        3,
        3,
    )
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).color(Color::Red),
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::damage(
                1,
                DamageTo::Each(ObjectFilter::creature().without_keyword(Keyword::Flying)),
            ),
        )
        .with_text("{T}: This creature deals 1 damage to each creature without flying."),
    )
}
