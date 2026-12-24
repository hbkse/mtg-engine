use crate::helpers::*;
use crate::ids::TROLLS_OF_TEL_JILAD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Trolls of Tel-Jilad: {1}{G}: Regenerate target green creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TROLLS_OF_TEL_JILAD,
        "Trolls of Tel-Jilad",
        "{5}{G}{G}",
        &["Troll", "Shaman"],
        5,
        6,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::creature().color(Color::Green),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{1}{G}: Regenerate target green creature."),
    )
}
