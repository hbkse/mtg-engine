use crate::helpers::*;
use crate::ids::RIKU_OF_TWO_REFLECTIONS;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Riku of Two Reflections: Whenever you cast an instant or sorcery spell, you may pay {U}{R}. If you do, copy that spell. You may choose new targets for the copy.
// Whenever another nontoken creature you control enters, you may pay {G}{U}. If you do, create a token that's a copy of that creature.
pub fn card() -> CardDefinition {
    let may_pay = |mana: &str, then: Effect| Effect::PayOrElse {
        payer: PlayerRef::Controller,
        cost: ResolutionCost::Mana {
            mana: cost(mana),
            life: 0,
        },
        then: Some(Box::new(then)),
        otherwise: None,
    };
    CardDefinition::creature(RIKU_OF_TWO_REFLECTIONS, "Riku of Two Reflections", "{2}{G}{U}{R}", &["Human", "Wizard"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                may_pay("{U}{R}", Effect::copy_spell(Objects::Triggering)),
            )
            .with_text("Whenever you cast an instant or sorcery spell, you may pay {U}{R}. If you do, copy that spell. You may choose new targets for the copy."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().token(false).other()),
                vec![],
                may_pay(
                    "{G}{U}",
                    token_copy(Objects::Triggering, CopyExceptions::default()),
                ),
            )
            .with_text("Whenever another nontoken creature you control enters, you may pay {G}{U}. If you do, create a token that's a copy of that creature."),
        )
}
