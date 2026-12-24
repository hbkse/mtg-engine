use crate::ids::CONFIRM_SUSPICIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Confirm Suspicions: Counter target spell.
// Investigate three times. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONFIRM_SUSPICIONS, "Confirm Suspicions", "{3}{U}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell())],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::investigate_by(PlayerRef::Controller, Amount::Fixed(3)),
        ]),
    )
}
