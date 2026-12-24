use crate::helpers::*;
use crate::ids::RUXA_PATIENT_PROFESSOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;
// Ruxa, Patient Professor: Whenever Ruxa enters or attacks, return target creature card with no abilities from your graveyard to your hand.
// Creatures you control with no abilities get +1/+1.
// For each creature you control with no abilities, you may have that creature assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    // Rule 113.1: "no abilities".
    let vanilla = || creatures_you_control().with_no_abilities();
    CardDefinition::creature(RUXA_PATIENT_PROFESSOR, "Ruxa, Patient Professor", "{2}{G}{G}", &["Bear", "Druid"], 4, 4)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(
                    creature_card_in_your_graveyard().with_no_abilities(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("Whenever Ruxa enters or attacks, return target creature card with no abilities from your graveyard to your hand."),
        )
        .with_ability(Ability::anthem(vanilla(), 1, 1))
        .with_ability(Ability::Static(StaticAbility::as_though_unblocked(
            vanilla(),
        )))
}
