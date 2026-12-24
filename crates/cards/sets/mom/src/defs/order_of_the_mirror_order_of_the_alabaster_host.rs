use crate::helpers::*;
use crate::ids::ORDER_OF_THE_MIRROR_ORDER_OF_THE_ALABASTER_HOST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Order of the Mirror: {3}{W/P}: Transform this creature. Activate only as a sorcery. ({W/P} can be paid with either {W} or 2 life.)
// // Order of the Alabaster Host: Whenever this creature becomes blocked by a creature, the blocking creature gets -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORDER_OF_THE_MIRROR_ORDER_OF_THE_ALABASTER_HOST,
        "Order of the Mirror",
        "{1}{U}",
        &["Human", "Knight"],
        2,
        1,
    )
    .with_ability(transform_ability(
        "{3}{W/P}",
        "{3}{W/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            ORDER_OF_THE_MIRROR_ORDER_OF_THE_ALABASTER_HOST,
            "Order of the Alabaster Host",
            "",
            &["Phyrexian", "Knight"],
            3,
            3,
        )
        .with_color_indicator(&[Color::White, Color::Blue])
        .with_ability(
            Ability::triggered(
                // Rule 509.3d.
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: None,
                },
                vec![],
                Effect::pump(Objects::Triggering, -1, -1),
            )
            .with_text("Whenever this creature becomes blocked by a creature, the blocking creature gets -1/-1 until end of turn."),
        ),
    )
}
