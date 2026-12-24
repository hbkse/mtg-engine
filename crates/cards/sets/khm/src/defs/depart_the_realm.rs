use crate::helpers::*;
use crate::ids::DEPART_THE_REALM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Depart the Realm: Return target nonland permanent to its owner's hand.
// Foretell {U} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEPART_THE_REALM, "Depart the Realm", "{1}{U}")
        .spell(
            vec![TargetSpec::object(nonland_permanent())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_ability(Ability::foretell("{U}"))
}
