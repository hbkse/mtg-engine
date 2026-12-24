use crate::helpers::*;
use crate::ids::MAGE_RING_RESPONDER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Mage-Ring Responder: This creature doesn't untap during your untap step.
// {7}: Untap this creature.
// Whenever this creature attacks, it deals 7 damage to target creature defending player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGE_RING_RESPONDER,
        "Mage-Ring Responder",
        "{7}",
        &["Golem"],
        7,
        7,
    )
    .also_type(Artifact)
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::activated(vec![mana("{7}")], vec![], Effect::Untap(Objects::This))
            .with_text("{7}: Untap this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::DefendingPlayer),
            )],
            Effect::damage(7, 0),
        )
        .with_text("Whenever this creature attacks, it deals 7 damage to target creature defending player controls."),
    )
}
