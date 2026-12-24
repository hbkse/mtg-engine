use crate::ids::TRAXOS_SCOURGE_ETERNAL;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Traxos, Scourge Eternal: Trample. Traxos doesn't untap during your untap step. Whenever you cast an artifact or creature spell, untap Traxos.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAXOS_SCOURGE_ETERNAL,
        "Traxos, Scourge Eternal",
        "{4}",
        &["Dragon", "Construct"],
        5,
        4,
    )
    .also_type(Artifact)
    .legendary()
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_type(&[Artifact, Creature]),
            ),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast an artifact or creature spell, untap Traxos."),
    )
}
