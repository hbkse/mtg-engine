use crate::ids::COFFIN_PURGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Coffin Purge: Exile target card from a graveyard.
// Flashback {B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(COFFIN_PURGE, "Coffin Purge", "{B}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::exile(Objects::Target(0)),
        )
        .with_ability(Ability::flashback("{B}"))
}
