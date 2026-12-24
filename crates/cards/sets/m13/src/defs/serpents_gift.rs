use crate::ids::SERPENTS_GIFT;
use mtg_engine_core::ability::Keyword::Deathtouch;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Serpent's Gift: Target creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SERPENTS_GIFT, "Serpent's Gift", "{2}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::gain_keyword(Objects::Target(0), Deathtouch),
    )
}
