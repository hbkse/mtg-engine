use crate::ids::SANGUINE_SACRAMENT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Sanguine Sacrament: You gain twice X life. Put Sanguine Sacrament on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SANGUINE_SACRAMENT, "Sanguine Sacrament", "{X}{W}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(Amount::X), 2),
            },
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: LibraryPosition::Bottom,
            },
        ]),
    )
}
