use crate::ids::NAYA_CHARM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Naya Charm: Choose one —
// • Naya Charm deals 3 damage to target creature.
// • Return target card from a graveyard to its owner's hand.
// • Tap all creatures target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NAYA_CHARM, "Naya Charm", "{R}{G}{W}").modal(vec![
        (vec![TargetSpec::creature()], Effect::damage(3, 0)),
        (
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::player()],
            Effect::Tap(Objects::Matching(
                ObjectFilter::creature().controlled_by_target(0),
            )),
        ),
    ])
}
