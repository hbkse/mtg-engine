use crate::helpers::*;
use crate::ids::QUANTUM_ENTANGLEMENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Quantum Entanglement: Flash
// When this enchantment enters and at the beginning of your end step, you may pay {1}{W}. When you do, exile target creature you control, then return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(QUANTUM_ENTANGLEMENT, "Quantum Entanglement", "{1}{W}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::your_end_step()]),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}{W}"),
                        life: 0,
                    },
                    // Rule 603.12: a reflexive trigger, its target chosen once paid.
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature().you_control()],
                        effect: Box::new(Effect::seq(vec![
                            Effect::exile(Objects::Target(0)).named("exiled"),
                            // "That card": the object it became in exile (400.7j).
                            Effect::PutOntoBattlefield {
                                what: Objects::named("exiled"),
                                owner_controls: true,
                                under: None,
                                attached_to: None,
                                tapped: false,
                                counters: vec![],
                            },
                        ])),
                    })),
                    otherwise: None,
                },
            )
            .with_text("When this enchantment enters and at the beginning of your end step, you may pay {1}{W}. When you do, exile target creature you control, then return that card to the battlefield under its owner's control."),
        )
}
