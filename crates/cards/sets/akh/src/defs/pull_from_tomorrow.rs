use crate::helpers::*;
use crate::ids::PULL_FROM_TOMORROW;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Pull from Tomorrow: Draw X cards, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PULL_FROM_TOMORROW, "Pull from Tomorrow", "{X}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::X,
            },
            discard(1),
        ]),
    )
}
