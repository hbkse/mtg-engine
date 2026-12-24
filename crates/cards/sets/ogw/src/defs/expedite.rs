use crate::ids::EXPEDITE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Expedite: Target creature gains haste until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EXPEDITE, "Expedite", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            Effect::draw(1),
        ]),
    )
}
