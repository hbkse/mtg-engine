use crate::helpers::ice_age::doesnt_untap;
use crate::helpers::*;
use crate::ids::MUDSLIDE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};
use mtg_engine_core::turn::Step;

// Mudslide: Creatures without flying don't untap during their controllers' untap steps.
// At the beginning of each player's upkeep, that player may choose any number of tapped creatures without flying they control and pay {2} for each creature chosen this way. If the player does, untap those creatures.
pub fn card() -> CardDefinition {
    let grounded = || ObjectFilter::creature().without_keyword(Keyword::Flying);
    let chosen = || count(ObjectFilter::creature().among(Objects::named("chosen")));
    CardDefinition::enchantment(MUDSLIDE,"Mudslide","{2}{R}")
.with_ability(doesnt_untap(grounded()))
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::seq(vec![Effect::choose_any_number(PlayerRef::Triggering, grounded().tapped(true).controlled_by(ControllerFilter::TriggeringPlayer)).named("chosen"), Effect::when(Condition::AmountAtLeast { amount: chosen(), n: 1 }, Effect::PayOrElse { payer: PlayerRef::Triggering, cost: ResolutionCost::ManaAmount { amount: Amount::Scaled(Box::new(chosen()), 2) }, then: Some(Box::new(Effect::Untap(Objects::named("chosen")))), otherwise: None })])).with_text("At the beginning of each player's upkeep, that player may choose any number of tapped creatures without flying they control and pay {2} for each creature chosen this way. If the player does, untap those creatures."))
}
