use crate::ids::CONJURERS_CLOSET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Conjurer's Closet: At the beginning of your end step, you may exile target creature you control, then return that card to the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONJURERS_CLOSET, "Conjurer's Closet", "{5}").with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![TargetSpec::creature().you_control()],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::put_onto_battlefield(Objects::named("exiled")),
                ])),
            },
        )
        .with_text("At the beginning of your end step, you may exile target creature you control, then return that card to the battlefield under your control."),
    )
}
