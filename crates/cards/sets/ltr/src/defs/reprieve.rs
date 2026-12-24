use crate::helpers::*;
use crate::ids::REPRIEVE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reprieve: Return target spell to its owner's hand.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REPRIEVE, "Reprieve", "{1}{W}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
