use crate::ids::STEADY_PROGRESS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Steady Progress: Proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STEADY_PROGRESS, "Steady Progress", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![Effect::Proliferate, Effect::draw(1)]),
    )
}
