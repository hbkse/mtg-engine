use crate::helpers::*;
use crate::ids::ASHCOAT_OF_THE_SHADOW_SWARM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, ResolutionCost,
    RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Ashcoat of the Shadow Swarm: Whenever Ashcoat attacks or blocks, other Rats you control get +X/+X until end of turn, where X is the number of Rats you control.
// At the beginning of your end step, you may mill four cards. If you do, return up to two Rat creature cards from your graveyard to your hand. (To mill a card, put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    let rats = || ObjectFilter::permanent().subtype("Rat").you_control();
    CardDefinition::creature(ASHCOAT_OF_THE_SHADOW_SWARM, "Ashcoat of the Shadow Swarm", "{3}{B}", &["Rat", "Warlock"], 3, 4)
        .legendary()
        .with_ability(Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_attacks(),
                // Rule 509.3a: once, however many creatures it blocks.
                Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: false, blocked: None },
            ]),
            vec![],
            Effect::Pump { what: Objects::Matching(rats().other()), power: count(rats()), toughness: count(rats()) },
        ).with_text("Whenever Ashcoat attacks or blocks, other Rats you control get +X/+X until end of turn, where X is the number of Rats you control."))
        .with_ability(Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                // Rule 701.17b: it can't be chosen with fewer than four cards.
                cost: ResolutionCost::Perform {
                    effect: Box::new(Effect::Mill { player: PlayerRef::Controller, count: Amount::Fixed(4) }),
                    payable: Some(Condition::AmountAtLeast {
                        amount: count(ObjectFilter::card_in_library().you_own()),
                        n: 4,
                    }),
                },
                then: Some(Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Graveyard,
                    filter: creature_card_in_your_graveyard().subtype("Rat"),
                    min: 0,
                    max: 2,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                })),
                otherwise: None,
            },
        ).with_text("At the beginning of your end step, you may mill four cards. If you do, return up to two Rat creature cards from your graveyard to your hand."))
}
