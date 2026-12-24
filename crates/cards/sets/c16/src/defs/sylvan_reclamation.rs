use crate::helpers::*;
use crate::ids::SYLVAN_RECLAMATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sylvan Reclamation: Exile up to two target artifacts and/or enchantments.
// Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SYLVAN_RECLAMATION, "Sylvan Reclamation", "{3}{G}{W}")
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment()).up_to(Amount::Fixed(2))],
            Effect::exile(Objects::EachTarget),
        )
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
