use crate::ids::CLOAK_OF_FEATHERS;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cloak of Feathers: Target creature gains flying until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLOAK_OF_FEATHERS, "Cloak of Feathers", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
            Effect::draw(1),
        ]),
    )
}
