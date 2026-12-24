use crate::helpers::*;
use crate::ids::WANDERING_MAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wandering Mage: {W}, Pay 1 life: Prevent the next 2 damage that would be dealt to target creature this turn.
// {U}: Prevent the next 1 damage that would be dealt to target Cleric or Wizard creature this turn.
// {B}, Put a -1/-1 counter on a creature you control: Prevent the next 2 damage that would be dealt to target player or planeswalker this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WANDERING_MAGE,"Wandering Mage","{W}{U}{B}",&["Human","Cleric","Wizard"],0,3)
.with_ability(Ability::activated(vec![mana("{W}"), Cost::PayLife(1)], vec![TargetSpec::creature()], Effect::prevent_next_damage_to_target(0, Amount::Fixed(2))).with_text("{W}, Pay 1 life: Prevent the next 2 damage that would be dealt to target creature this turn."))
.with_ability(Ability::activated(vec![mana("{U}")], vec![TargetSpec::object(ObjectFilter::creature().subtype("Cleric").subtype("Wizard"))], Effect::prevent_next_damage_to_target(0, Amount::Fixed(1))).with_text("{U}: Prevent the next 1 damage that would be dealt to target Cleric or Wizard creature this turn."))
.with_ability(
// Rule 701.68a: the cost is what blighting 1 is.
Ability::activated(vec![mana("{B}"), Cost::Blight(1)], vec![TargetSpec::player_or_planeswalker()], Effect::prevent_next_damage_to_target(0, Amount::Fixed(2))).with_text("{B}, Put a -1/-1 counter on a creature you control: Prevent the next 2 damage that would be dealt to target player or planeswalker this turn."))
}
