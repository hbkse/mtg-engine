use crate::ids::SKYCRASH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Skycrash: Destroy target artifact.
// Cycling {R} ({R}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SKYCRASH, "Skycrash", "{1}{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{R}"))
}
