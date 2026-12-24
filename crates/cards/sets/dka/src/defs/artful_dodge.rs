use crate::ids::ARTFUL_DODGE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Artful Dodge: Target creature can't be blocked this turn.
// Flashback {U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ARTFUL_DODGE, "Artful Dodge", "{U}")
        .with_ability(Ability::flashback("{U}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
}
