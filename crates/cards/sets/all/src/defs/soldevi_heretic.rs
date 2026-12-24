use crate::helpers::ice_age::target_may_draw;
use crate::helpers::*;
use crate::ids::SOLDEVI_HERETIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::TargetSpec;

// Soldevi Heretic: {W}, {T}: Prevent the next 2 damage that would be dealt to target creature this turn. Target opponent may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOLDEVI_HERETIC,"Soldevi Heretic","{2}{U}",&["Human","Cleric"],2,2)
.with_ability(Ability::activated(vec![mana("{W}"), Cost::Tap], vec![TargetSpec::creature(), TargetSpec::opponent()], Effect::seq(vec![Effect::prevent_next_damage_to_target(0, Amount::Fixed(2)), target_may_draw(1)])).with_text("{W}, {T}: Prevent the next 2 damage that would be dealt to target creature this turn. Target opponent may draw a card."))
}
