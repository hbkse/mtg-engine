use crate::ids::SHADOW_RIFT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Shadow Rift: Target creature gains shadow until end of turn. (It can block or be blocked by only creatures with shadow.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHADOW_RIFT, "Shadow Rift", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Shadow),
            Effect::draw(1),
        ]),
    )
}
