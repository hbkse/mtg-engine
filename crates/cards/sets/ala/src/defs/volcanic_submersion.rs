use crate::ids::VOLCANIC_SUBMERSION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Volcanic Submersion: Destroy target artifact or land.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOLCANIC_SUBMERSION, "Volcanic Submersion", "{4}{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Land]),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{2}"))
}
