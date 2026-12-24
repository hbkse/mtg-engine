use crate::ids::LACE_WITH_MOONGLOVE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Lace with Moonglove: Target creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy that creature.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LACE_WITH_MOONGLOVE, "Lace with Moonglove", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
            Effect::draw(1),
        ]),
    )
}
