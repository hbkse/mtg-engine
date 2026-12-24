use crate::helpers::*;
use crate::ids::ZELL_DINCHT;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Zell Dincht: You may play an additional land on each of your turns.
// Zell Dincht gets +1/+0 for each land you control.
// At the beginning of your end step, return a land you control to its owner's hand.
pub fn card() -> CardDefinition {
    let lands = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control()
    };
    CardDefinition::creature(
        ZELL_DINCHT,
        "Zell Dincht",
        "{2}{R}",
        &["Human", "Monk"],
        0,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(lands()),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(PlayerRef::Controller, lands(), 1).named("chosen"),
                Effect::ReturnToHand(Objects::named("chosen")),
            ]),
        )
        .with_text(
            "At the beginning of your end step, return a land you control to its owner's hand.",
        ),
    )
}
