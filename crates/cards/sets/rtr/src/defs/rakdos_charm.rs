use crate::ids::RAKDOS_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Rakdos Charm: Choose one —
// • Exile target player's graveyard.
// • Destroy target artifact.
// • Each creature deals 1 damage to its controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAKDOS_CHARM, "Rakdos Charm", "{B}{R}").modal(vec![
        (
            vec![TargetSpec::player()],
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::TargetPlayer(0)),
            )),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(Artifact),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![],
            // Rules 120.3 / 120.4a: all at once, each to its controller.
            Effect::DealDamage {
                from: Objects::Matching(ObjectFilter::creature()),
                to: DamageTo::ItsController,
                amount: Amount::Fixed(1),
            },
        ),
    ])
}
