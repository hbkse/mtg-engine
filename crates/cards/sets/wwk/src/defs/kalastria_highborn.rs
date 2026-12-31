use crate::helpers::*;
use crate::ids::KALASTRIA_HIGHBORN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Kalastria Highborn: Whenever this creature or another Vampire you control dies, you may pay {B}. If you do, target player loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KALASTRIA_HIGHBORN,
        "Kalastria Highborn",
        "{B}{B}",
        &["Vampire", "Shaman"],
        2,
        2,
    )
    .with_ability(Ability::triggered(
        Trigger::dies(this_or(ObjectFilter::permanent().you_control().subtype("Vampire"))),
        vec![TargetSpec::player()],
        Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Mana {
                mana: cost("{B}"),
                life: 0,
            },
            then: Some(Box::new(Effect::seq(vec![
                lose(2, PlayerRef::Target(0)),
                Effect::gain_life(2),
            ]))),
            otherwise: None,
        },
    ).with_text("Whenever this creature or another Vampire you control dies, you may pay {B}. If you do, target player loses 2 life and you gain 2 life."))
}
