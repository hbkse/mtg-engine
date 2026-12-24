use crate::helpers::*;
use crate::ids::KOYA_DEATH_FROM_ABOVE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Koya, Death from Above: Flying
// When Koya enters, exile up to one other target creature. At the beginning of the next end step, you may pay {3}{B}. If you don't, return that card to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOYA_DEATH_FROM_ABOVE,
        "Koya, Death from Above",
        "{2}{W}",
        &["Mutant", "Ninja", "Bird"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().other().optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7c.
                at_next_end_step(Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{3}{B}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        tapped: false,
                        counters: vec![],
                        under: None,
                        attached_to: None,
                    })),
                }),
            ]),
        )
        .with_text("When Koya enters, exile up to one other target creature. At the beginning of the next end step, you may pay {3}{B}. If you don't, return that card to the battlefield under its owner's control."),
    )
}
