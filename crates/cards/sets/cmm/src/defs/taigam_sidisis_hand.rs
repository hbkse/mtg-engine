use crate::helpers::*;
use crate::ids::TAIGAM_SIDISIS_HAND;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Taigam, Sidisi's Hand: Skip your draw step.
// At the beginning of your upkeep, look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard.
// {B}, {T}, Exile X cards from your graveyard: Target creature gets -X/-X until end of turn.
pub fn card() -> CardDefinition {
    // X is the number of cards exiled for the cost.
    let minus_x = || {
        Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::ExiledForCost,
                what: Aggregate::Count,
            }),
            -1,
        )
    };
    CardDefinition::creature(
        TAIGAM_SIDISIS_HAND,
        "Taigam, Sidisi's Hand",
        "{3}{U}{B}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::SkipStep {
        who: Who::You,
        step: Step::Draw,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::Graveyard,
                together: vec![],
            },
        )
        .with_text("At the beginning of your upkeep, look at the top three cards of your library. Put one of them into your hand and the rest into your graveyard."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{B}"),
                Cost::Tap,
                Cost::ExileAnyNumber {
                    filter: ObjectFilter::card_in_graveyard().you_own(),
                    together: vec![],
                },
            ],
            vec![TargetSpec::creature()],
            Effect::Pump {
                what: Objects::Target(0),
                power: minus_x(),
                toughness: minus_x(),
            },
        )
        .with_text("{B}, {T}, Exile X cards from your graveyard: Target creature gets -X/-X until end of turn."),
    )
}
