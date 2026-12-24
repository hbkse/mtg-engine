use crate::helpers::*;
use crate::ids::HELLKITE_CHARGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Hellkite Charger: Flying, haste
// Whenever this creature attacks, you may pay {5}{R}{R}. If you do, untap all attacking creatures and after this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HELLKITE_CHARGER,
        "Hellkite Charger",
        "{4}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{5}{R}{R}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::Untap(Objects::Matching(ObjectFilter::creature().attacking())),
                    Effect::additional_combat_phase(),
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {5}{R}{R}. If you do, untap all attacking creatures and after this phase, there is an additional combat phase."),
    )
}
