use crate::ids::GOLDEN_ARGOSY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Golden Argosy: Whenever Golden Argosy attacks, exile each creature that crewed it this turn. Return them to the battlefield tapped under their owner's control at the beginning of the next end step.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GOLDEN_ARGOSY, "Golden Argosy", "{4}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 6)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    // Rule 702.122c: each creature that crewed it this turn.
                    Effect::exile(Objects::Matching(ObjectFilter::creature().crewed_source())).named("exiled"),
                    // Rule 603.7c: the exiled cards follow the delayed ability.
                    Effect::delayed(
                        DelayedAt::NextEndStep,
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: true,
                            counters: vec![],
                        },
                    ),
                ]),
            )
            .with_text("Whenever Golden Argosy attacks, exile each creature that crewed it this turn. Return them to the battlefield tapped under their owner's control at the beginning of the next end step."),
        )
        .with_ability(Ability::crew(1))
}
