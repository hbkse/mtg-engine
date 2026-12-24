use crate::helpers::*;
use crate::ids::SEYMOUR_FLUX;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};

// Seymour Flux: At the beginning of your upkeep, you may pay 1 life. If you do, draw a card and put a +1/+1 counter on Seymour Flux.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEYMOUR_FLUX,
        "Seymour Flux",
        "{4}{B}",
        &["Spirit", "Avatar"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Life {
                    amount: Amount::Fixed(1),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::draw(1),
                    plus_one_counter_on(Objects::This),
                ]))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your upkeep, you may pay 1 life. If you do, draw a card and put a +1/+1 counter on Seymour Flux."),
    )
}
