use crate::helpers::*;
use crate::ids::BARBED_BACK_WURM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Barbed-Back Wurm: {B}: Target green creature blocking this creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARBED_BACK_WURM,
        "Barbed-Back Wurm",
        "{4}{B}",
        &["Wurm"],
        4,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::Green)
                    .in_combat_with_source()
                    .except(ObjectFilter::creature().attacking()),
            )],
            Effect::pump(0, -1, -1),
        )
        .with_text(
            "{B}: Target green creature blocking this creature gets -1/-1 until end of turn.",
        ),
    )
}
