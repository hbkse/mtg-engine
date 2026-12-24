use crate::helpers::*;
use crate::ids::LAST_CARESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Last Caress: Target player loses 1 life and you gain 1 life.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAST_CARESS, "Last Caress", "{2}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            lose(1, PlayerRef::Target(0)),
            Effect::gain_life(1),
            Effect::draw(1),
        ]),
    )
}
