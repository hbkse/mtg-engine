use crate::ids::IMPOLITE_ENTRANCE;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Impolite Entrance: Target creature gains trample and haste until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(IMPOLITE_ENTRANCE, "Impolite Entrance", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Trample),
            Effect::gain_keyword(Objects::Target(0), Haste),
            Effect::draw(1),
        ]),
    )
}
