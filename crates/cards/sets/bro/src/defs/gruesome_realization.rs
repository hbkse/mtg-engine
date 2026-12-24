use crate::helpers::*;
use crate::ids::GRUESOME_REALIZATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};

// Gruesome Realization: Choose one —
// • You draw two cards and you lose 2 life.
// • Creatures your opponents control get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRUESOME_REALIZATION, "Gruesome Realization", "{1}{B}{B}").modal(vec![
        (
            vec![],
            Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::Controller)]),
        ),
        (
            vec![],
            Effect::Pump {
                what: Objects::Matching(opponents_creatures()),
                power: Amount::Fixed(-1),
                toughness: Amount::Fixed(-1),
            },
        ),
    ])
}
