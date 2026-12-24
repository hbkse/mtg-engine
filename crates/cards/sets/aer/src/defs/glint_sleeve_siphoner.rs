use crate::helpers::*;
use crate::ids::GLINT_SLEEVE_SIPHONER;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};

// Glint-Sleeve Siphoner: Menace
// Whenever this creature enters or attacks, you get {E} (an energy counter).
// At the beginning of your upkeep, you may pay {E}{E}. If you do, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLINT_SLEEVE_SIPHONER,
        "Glint-Sleeve Siphoner",
        "{1}{B}",
        &["Human", "Rogue"],
        2,
        1,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::energy(PlayerRef::Controller, 1),
        )
        .with_text("Whenever this creature enters or attacks, you get {E} (an energy counter)."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy {
                    amount: Amount::Fixed(2),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::draw(1),
                    lose(1, PlayerRef::Controller),
                ]))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your upkeep, you may pay {E}{E}. If you do, you draw a card and you lose 1 life."),
    )
}
