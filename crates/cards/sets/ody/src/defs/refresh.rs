use crate::ids::REFRESH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Refresh: Regenerate target creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REFRESH, "Refresh", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::regenerate(Objects::Target(0)),
            Effect::draw(1),
        ]),
    )
}
