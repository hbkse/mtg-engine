use crate::ids::VOLCANIC_AWAKENING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Volcanic Awakening: Destroy target land.
// Storm (When you cast this spell, copy it for each spell cast before it this turn. You may choose new targets for the copies.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOLCANIC_AWAKENING, "Volcanic Awakening", "{4}{R}{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::storm())
}
