use crate::helpers::*;
use crate::ids::S_H_I_E_L_D_FLYING_CAR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// S.H.I.E.L.D. Flying Car: Flash
// Flying
// When this Vehicle enters, exile up to one target creature you control. Return that card to the battlefield under its owner's control at the beginning of the next end step.
// Crew 1
pub fn card() -> CardDefinition {
    CardDefinition::artifact(S_H_I_E_L_D_FLYING_CAR, "S.H.I.E.L.D. Flying Car", "{2}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_keywords(&[Flash, Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control().optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    // Rule 603.7c.
                    at_next_end_step(Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                ]),
            )
            .with_text("When this Vehicle enters, exile up to one target creature you control. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
        )
        .with_ability(Ability::crew(1))
}
