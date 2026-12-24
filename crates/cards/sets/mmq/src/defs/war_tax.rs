use crate::helpers::*;
use crate::ids::WAR_TAX;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// War Tax: {X}{U}: This turn, creatures can't attack unless their controller pays {X} for each attacking creature they control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WAR_TAX, "War Tax", "{2}{U}").with_ability(
    Ability::activated(vec![mana("{X}{U}")], vec![],
        // A rule for the turn, so creatures that arrive later have it too
        // (rule 611.2c); X is the one announced.
        Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::cost_to_attack(ObjectFilter::creature(), Who::Any, cost("{X}")).or_planeswalkers().with_x_is(Amount::X))]))
    .with_text("{X}{U}: This turn, creatures can't attack unless their controller pays {X} for each attacking creature they control."))
}
