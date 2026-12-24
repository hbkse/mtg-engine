use crate::helpers::*;
use crate::ids::SERAPH_OF_NEW_CAPENNA_SERAPH_OF_NEW_PHYREXIA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;

// Seraph of New Capenna: Flying
// {4}{B/P}: Transform this creature. Activate only as a sorcery. ({B/P} can be paid with either {B} or 2 life.)
// // Seraph of New Phyrexia: Flying
// Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, this creature gets +2/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERAPH_OF_NEW_CAPENNA_SERAPH_OF_NEW_PHYREXIA,
        "Seraph of New Capenna",
        "{2}{W}",
        &["Angel", "Soldier"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(transform_ability(
        "{4}{B/P}",
        "{4}{B/P}: Transform this creature. Activate only as a sorcery.",
    ))
    .with_back_face(
        CardDefinition::creature(
            SERAPH_OF_NEW_CAPENNA_SERAPH_OF_NEW_PHYREXIA,
            "Seraph of New Phyrexia",
            "",
            &["Phyrexian", "Angel"],
            3,
            3,
        )
        .with_color_indicator(&[Color::Black, Color::White])
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: artifact_or_creature().other(),
                    },
                    then: Some(Box::new(Effect::pump_self(2, 1))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, this creature gets +2/+1 until end of turn."),
        ),
    )
}
