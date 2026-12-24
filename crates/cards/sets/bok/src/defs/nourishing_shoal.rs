use crate::helpers::*;
use crate::ids::NOURISHING_SHOAL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::mana::Color;

// Nourishing Shoal: You may exile a green card with mana value X from your hand rather than pay this spell's mana cost.
// You gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NOURISHING_SHOAL, "Nourishing Shoal", "{X}{G}{G}")
        .with_subtypes(&["Arcane"])
        .with_ability(shoal_cost(Color::Green))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        )
}
