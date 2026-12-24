use crate::helpers::*;
use crate::ids::HATE_WEAVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hate Weaver: {2}: Target blue or red creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HATE_WEAVER,
        "Hate Weaver",
        "{1}{B}",
        &["Zombie", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            // "Blue or red": one color predicate, at least one of.
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::Blue)
                    .color(Color::Red),
            )],
            Effect::pump(0, 1, 0),
        )
        .with_text("{2}: Target blue or red creature gets +1/+0 until end of turn."),
    )
}
