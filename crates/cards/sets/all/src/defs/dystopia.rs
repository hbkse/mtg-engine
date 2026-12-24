use crate::helpers::*;
use crate::ids::DYSTOPIA;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Dystopia: Cumulative upkeep—Pay 1 life. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// At the beginning of each player's upkeep, that player sacrifices a green or white permanent of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DYSTOPIA,"Dystopia","{1}{B}{B}")
.with_ability(Ability::cumulative_upkeep_with(ResolutionCost::Life { amount: Amount::Fixed(1) }, "Cumulative upkeep—Pay 1 life."))
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![], Effect::PlayerSacrifices { player: PlayerRef::ActivePlayer, filter: ObjectFilter::permanent().color(Color::Green).color(Color::White), count: Amount::Fixed(1) }).with_text("At the beginning of each player's upkeep, that player sacrifices a green or white permanent of their choice."))
}
