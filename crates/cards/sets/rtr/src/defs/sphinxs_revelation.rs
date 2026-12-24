use crate::ids::SPHINXS_REVELATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Sphinx's Revelation: You gain X life and draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPHINXS_REVELATION, "Sphinx's Revelation", "{X}{W}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::X,
            },
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
        ]),
    )
}
