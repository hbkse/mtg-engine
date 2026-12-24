use crate::ids::BRAMBLECRUSH;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bramblecrush: Destroy target noncreature permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRAMBLECRUSH, "Bramblecrush", "{2}{G}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().not_type(CardType::Creature),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
