use crate::ids::PSYCHIC_DRAIN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Psychic Drain: Target player mills X cards and you gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PSYCHIC_DRAIN, "Psychic Drain", "{X}{U}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::X,
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
        ]),
    )
}
