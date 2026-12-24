use crate::helpers::*;
use crate::ids::HOMARID_SHAMAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Homarid Shaman: {U}: Tap target green creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOMARID_SHAMAN,
        "Homarid Shaman",
        "{2}{U}{U}",
        &["Homarid", "Shaman"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Green),
            )],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{U}: Tap target green creature."),
    )
}
