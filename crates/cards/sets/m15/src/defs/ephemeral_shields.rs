use crate::ids::EPHEMERAL_SHIELDS;
use mtg_engine_core::ability::Keyword::{Convoke, Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ephemeral Shields: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Target creature gains indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EPHEMERAL_SHIELDS, "Ephemeral Shields", "{1}{W}")
        .with_keywords(&[Convoke])
        .spell(
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Indestructible),
        )
}
