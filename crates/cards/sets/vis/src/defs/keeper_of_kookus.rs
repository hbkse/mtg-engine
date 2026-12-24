use crate::helpers::*;
use crate::ids::KEEPER_OF_KOOKUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Keeper of Kookus: {R}: This creature gains protection from red until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KEEPER_OF_KOOKUS,
        "Keeper of Kookus",
        "{R}",
        &["Goblin"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}")],
            vec![],
            Effect::gain_ability(
                Objects::This,
                Ability::ProtectionFrom(ObjectFilter::in_zone(FilterZone::Any).color(Color::Red)),
            ),
        )
        .with_text("{R}: This creature gains protection from red until end of turn."),
    )
}
