use crate::helpers::*;
use crate::ids::SCREECHING_BAT_STALKING_VAMPIRE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Screeching Bat: Flying
// At the beginning of your upkeep, you may pay {2}{B}{B}. If you do, transform this creature.
// // Stalking Vampire: At the beginning of your upkeep, you may pay {2}{B}{B}. If you do, transform this creature.
fn pay_to_transform() -> Ability {
    Ability::triggered(
        Trigger::your_upkeep(),
        vec![],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{2}{B}{B}"),
                life: 0,
            },
            then: Some(Box::new(Effect::Transform(Objects::This))),
            otherwise: None,
        },
    )
    .with_text("At the beginning of your upkeep, you may pay {2}{B}{B}. If you do, transform this creature.")
}

pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCREECHING_BAT_STALKING_VAMPIRE,
        "Screeching Bat",
        "{2}{B}",
        &["Bat"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(pay_to_transform())
    .with_back_face(
        CardDefinition::creature(
            SCREECHING_BAT_STALKING_VAMPIRE,
            "Stalking Vampire",
            "",
            &["Vampire"],
            5,
            5,
        )
        .with_color_indicator(&[Color::Black])
        .with_ability(pay_to_transform()),
    )
}
