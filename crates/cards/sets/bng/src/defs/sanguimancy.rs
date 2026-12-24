use crate::ids::SANGUIMANCY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Sanguimancy: You draw X cards and you lose X life, where X is your devotion to black.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SANGUIMANCY, "Sanguimancy", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Devotion(vec![Color::Black]),
            },
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Devotion(vec![Color::Black]),
            },
        ]),
    )
}
