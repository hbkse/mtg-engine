use crate::helpers::*;
use crate::ids::XIAHOU_DUN_THE_ONE_EYED;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Xiahou Dun, the One-Eyed: Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
// Sacrifice Xiahou Dun: Return target black card from your graveyard to your hand. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(XIAHOU_DUN_THE_ONE_EYED, "Xiahou Dun, the One-Eyed", "{2}{B}{B}", &["Human", "Soldier"], 3, 2).legendary().with_keywords(&[Keyword::Horsemanship]).with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().color(Color::Black).you_control())], Effect::ReturnToHand(Objects::Target(0)))).with_text("Sacrifice Xiahou Dun: Return target black card from your graveyard to your hand. Activate only during your turn, before attackers are declared."))
}
