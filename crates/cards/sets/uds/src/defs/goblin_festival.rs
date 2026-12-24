use crate::helpers::*;
use crate::ids::GOBLIN_FESTIVAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Goblin Festival: {2}: This enchantment deals 1 damage to any target. Flip a coin. If you lose the flip, choose one of your opponents. That player gains control of this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GOBLIN_FESTIVAL, "Goblin Festival", "{1}{R}")
.with_ability(Ability::activated(vec![mana("{2}")], vec![TargetSpec::any_target()], Effect::seq(vec![Effect::damage(1, 0), Effect::flip_coin(None, Some(Effect::GainControl { what: Objects::This, player: PlayerRef::EachOpponent, until_end_of_turn: false }))])).with_text("{2}: This enchantment deals 1 damage to any target. Flip a coin. If you lose the flip, choose one of your opponents. That player gains control of this enchantment."))
}
