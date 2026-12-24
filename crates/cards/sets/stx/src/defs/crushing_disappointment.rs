use crate::helpers::*;
use crate::ids::CRUSHING_DISAPPOINTMENT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Crushing Disappointment: Each player loses 2 life. You draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRUSHING_DISAPPOINTMENT, "Crushing Disappointment", "{3}{B}").spell(
        vec![],
        Effect::seq(vec![lose(2, PlayerRef::EachPlayer), Effect::draw(2)]),
    )
}
