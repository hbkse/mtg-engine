use crate::ids::PURIFY_THE_GRAVE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Purify the Grave: Exile target card from a graveyard.
// Flashback {W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(PURIFY_THE_GRAVE, "Purify the Grave", "{W}")
        .with_ability(Ability::flashback("{W}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::exile(Objects::Target(0)),
        )
}
