use crate::helpers::*;
use crate::ids::RAZORFIN_ABOLISHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Razorfin Abolisher: {1}{U}, {T}: Return target creature with a counter on it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZORFIN_ABOLISHER,
        "Razorfin Abolisher",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::creature().with_any_counter(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{1}{U}, {T}: Return target creature with a counter on it to its owner's hand."),
    )
}
