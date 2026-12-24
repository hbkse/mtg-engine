use crate::ids::DISSENTERS_DELIVERANCE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dissenter's Deliverance: Destroy target artifact.
// Cycling {G} ({G}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DISSENTERS_DELIVERANCE, "Dissenter's Deliverance", "{1}{G}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{G}"))
}
