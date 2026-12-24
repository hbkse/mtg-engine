use crate::ids::MURDEROUS_COMPULSION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Murderous Compulsion: Destroy target tapped creature.
// Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MURDEROUS_COMPULSION, "Murderous Compulsion", "{1}{B}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::madness("{1}{B}"))
}
