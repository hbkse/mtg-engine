use crate::helpers::*;
use crate::ids::KISHLA_TRAWLERS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::TargetSpec;

// Kishla Trawlers: When this creature enters, you may exile a creature card from your graveyard. When you do, return target instant or sorcery card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KISHLA_TRAWLERS,
        "Kishla Trawlers",
        "{2}{U}",
        &["Human", "Citizen"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: creature_card_in_your_graveyard(),
                min: 0,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            }.named("taken"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("taken"),
                    n: 1,
                },
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            ),
        ]))
        .with_text("When this creature enters, you may exile a creature card from your graveyard. When you do, return target instant or sorcery card from your graveyard to your hand."),
    )
}
