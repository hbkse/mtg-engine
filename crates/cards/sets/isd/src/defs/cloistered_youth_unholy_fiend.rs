use crate::helpers::*;
use crate::ids::CLOISTERED_YOUTH_UNHOLY_FIEND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Cloistered Youth: At the beginning of your upkeep, you may transform this creature.
// // Unholy Fiend: At the beginning of your end step, you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOISTERED_YOUTH_UNHOLY_FIEND,
        "Cloistered Youth",
        "{1}{W}",
        &["Human"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Transform(Objects::This)),
            },
        )
        .with_text("At the beginning of your upkeep, you may transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            CLOISTERED_YOUTH_UNHOLY_FIEND,
            "Unholy Fiend",
            "",
            &["Horror"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Black])
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                lose(1, PlayerRef::Controller),
            )
            .with_text("At the beginning of your end step, you lose 1 life."),
        ),
    )
}
