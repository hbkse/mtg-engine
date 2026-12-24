use crate::ids::LEAP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Leap: Target creature gains flying until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LEAP, "Leap", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::draw(1),
        ]),
    )
}
