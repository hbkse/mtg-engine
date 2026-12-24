use crate::ids::GOD_PHARAOHS_FAITHFUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// God-Pharaoh's Faithful: Whenever you cast a blue, black, or red spell, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOD_PHARAOHS_FAITHFUL,
        "God-Pharaoh's Faithful",
        "{W}",
        &["Human", "Wizard"],
        0,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell()
                    .color(Color::Blue)
                    .color(Color::Black)
                    .color(Color::Red),
            ),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever you cast a blue, black, or red spell, you gain 1 life."),
    )
}
