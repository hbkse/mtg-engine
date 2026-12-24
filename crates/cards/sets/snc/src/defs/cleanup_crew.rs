use crate::ids::CLEANUP_CREW;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cleanup Crew: When this creature enters, choose one —
// • Destroy target artifact.
// • Destroy target enchantment.
// • Exile target card from a graveyard.
// • You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLEANUP_CREW,
        "Cleanup Crew",
        "{4}{G}{G}",
        &["Human", "Citizen"],
        6,
        6,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                    Effect::exile(Objects::Target(0)),
                ),
                (vec![], Effect::gain_life(4)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    )
}
