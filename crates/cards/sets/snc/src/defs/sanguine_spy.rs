use crate::helpers::*;
use crate::ids::SANGUINE_SPY;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::ObjectFilter;

// Sanguine Spy: Menace, lifelink
// {1}, Sacrifice another creature: Surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
// At the beginning of your end step, if there are five or more mana values among cards in your graveyard, you may pay 2 life. If you do, draw a card.
pub fn card() -> CardDefinition {
    // Obscura: five or more different mana values among cards in your graveyard.
    let five_mana_values = Condition::AmountAtLeast {
        amount: Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::card_in_graveyard().you_own()),
            what: Aggregate::DistinctManaValues,
        },
        n: 5,
    };
    CardDefinition::creature(
        SANGUINE_SPY,
        "Sanguine Spy",
        "{2}{B}",
        &["Vampire", "Rogue"],
        2,
        3,
    )
    .with_keywords(&[Menace, Lifelink])
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            Effect::surveil(1),
        )
        .with_text("{1}, Sacrifice another creature: Surveil 1."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            five_mana_values,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: ManaCost::default(),
                    life: 2,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, if there are five or more mana values among cards in your graveyard, you may pay 2 life. If you do, draw a card."),
    )
}
