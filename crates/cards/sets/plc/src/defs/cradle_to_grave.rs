use crate::ids::CRADLE_TO_GRAVE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cradle to Grave: Destroy target nonblack creature that entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CRADLE_TO_GRAVE, "Cradle to Grave", "{1}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .not_color(Color::Black)
                .entered_zone_this_turn(),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
