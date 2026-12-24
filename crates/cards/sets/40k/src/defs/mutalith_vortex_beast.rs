use crate::helpers::*;
use crate::ids::MUTALITH_VORTEX_BEAST;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mutalith Vortex Beast: Trample
// Warp Vortex — When this creature enters, flip a coin for each opponent you have. For each flip you win, draw a card. For each flip you lose, this creature deals 3 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUTALITH_VORTEX_BEAST, "Mutalith Vortex Beast", "{4}{U}{R}", &["Mutant", "Beast"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            // Two players: one flip, for the one opponent.
            Ability::when_enters(Effect::flip_coin(Some(Effect::draw(1)), Some(each_opponent_damage(3)))).with_text("Warp Vortex — When this creature enters, flip a coin for each opponent you have. For each flip you win, draw a card. For each flip you lose, this creature deals 3 damage to that player."),
        )
}
