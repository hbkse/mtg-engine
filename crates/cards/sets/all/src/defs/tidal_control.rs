use crate::helpers::ice_age::by_any_player;
use crate::helpers::*;
use crate::ids::TIDAL_CONTROL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tidal Control: Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Pay 2 life or {2}: Counter target red or green spell. Any player may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TIDAL_CONTROL,"Tidal Control","{1}{U}{U}")
.with_ability(Ability::cumulative_upkeep("{2}"))
.with_ability(by_any_player(Ability::activated(vec![Cost::LifeOrPay { life: 2, mana: cost("{2}") }], vec![TargetSpec::object(ObjectFilter::spell().color(Color::Red).color(Color::Green))], Effect::counter(0))).with_text("Pay 2 life or {2}: Counter target red or green spell. Any player may activate this ability."))
}
