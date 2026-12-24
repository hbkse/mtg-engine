use crate::helpers::*;
use crate::ids::ICHORID;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, ResolutionCost,
    RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Ichorid: Haste
// At the beginning of the end step, sacrifice this creature.
// At the beginning of your upkeep, if this card is in your graveyard, you may exile a black creature card other than this card from your graveyard. If you do, return this card to the battlefield.
pub fn card() -> CardDefinition {
    let fodder = || {
        ObjectFilter::card_in_graveyard()
            .you_own()
            .with_type(CardType::Creature)
            .color(Color::Black)
            .other()
    };
    CardDefinition::creature(ICHORID, "Ichorid", "{3}{B}", &["Horror"], 3, 1)
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::triggered(Trigger::step_begins(Step::End, Who::Any), vec![], Effect::sacrifice(Objects::This)).with_text("At the beginning of the end step, sacrifice this creature."))
    // Rule 113.6k: it works from the graveyard; 603.4: checked again as it
    // resolves.
    .with_ability(Ability::triggered_from_graveyard(Trigger::your_upkeep(), Some(Condition::this_card_in_your_graveyard()), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Perform { effect: Box::new(Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::GraveyardOf(PlayerRef::Controller), filter: fodder(), min: 1, max: 1, destination: CardDestination::Exile, rest: RestDestination::Stay, together: vec![] }), payable: Some(Condition::AmountAtLeast { amount: count(fodder()), n: 1 }) }, then: Some(Box::new(Effect::put_onto_battlefield(Objects::This))), otherwise: None }).with_text("At the beginning of your upkeep, if this card is in your graveyard, you may exile a black creature card other than this card from your graveyard. If you do, return this card to the battlefield."))
}
