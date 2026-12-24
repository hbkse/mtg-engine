use crate::helpers::*;
use crate::ids::ACE_FEARLESS_REBEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ace, Fearless Rebel: Nitro-9 — Whenever Ace attacks, you may sacrifice an artifact. When you do, put a +1/+1 counter on Ace, then it fights up to one target creature defending player controls.
// Doctor's companion (You can have two commanders if the other is the Doctor.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ACE_FEARLESS_REBEL, "Ace, Fearless Rebel", "{3}{G}", &["Human", "Rebel"], 2, 2)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control(),
                },
                // Rule 603.12: its target is chosen once the artifact is
                // sacrificed.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(opponents_creature()).optional()],
                    effect: Box::new(Effect::seq(vec![
                        Effect::plus_one_counters_on_self(1),
                        Effect::Fight { a: Objects::This, b: Objects::Target(0) },
                    ])),
                })),
                otherwise: None,
            },
        )
        .with_text("Nitro-9 — Whenever Ace attacks, you may sacrifice an artifact. When you do, put a +1/+1 counter on Ace, then it fights up to one target creature defending player controls."),
    )
    .with_keywords(&[Keyword::DoctorsCompanion])
}
