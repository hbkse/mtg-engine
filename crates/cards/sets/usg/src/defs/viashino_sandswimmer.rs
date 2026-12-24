use crate::helpers::*;
use crate::ids::VIASHINO_SANDSWIMMER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Viashino Sandswimmer: {R}: Flip a coin. If you win the flip, return this creature to its owner's hand. If you lose the flip, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VIASHINO_SANDSWIMMER, "Viashino Sandswimmer", "{2}{R}{R}", &["Lizard"], 3, 2)
.with_ability(Ability::activated(vec![mana("{R}")], vec![], Effect::flip_coin(Some(Effect::ReturnToHand(Objects::This)), Some(Effect::sacrifice(Objects::This)))).with_text("{R}: Flip a coin. If you win the flip, return this creature to its owner's hand. If you lose the flip, sacrifice this creature."))
}
