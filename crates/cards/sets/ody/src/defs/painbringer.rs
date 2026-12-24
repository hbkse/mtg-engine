use crate::ids::PAINBRINGER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Painbringer: {T}, Exile any number of cards from your graveyard: Target creature gets -X/-X until end of turn, where X is the number of cards exiled this way.
pub fn card() -> CardDefinition {
    let exiled = || {
        Amount::Scaled(
            Box::new(Amount::Aggregate {
                over: Objects::ExiledForCost,
                what: Aggregate::Count,
            }),
            -1,
        )
    };
    CardDefinition::creature(PAINBRINGER, "Painbringer", "{2}{B}{B}", &["Human", "Minion"], 1, 1)
    .with_ability(Ability::activated(vec![Cost::Tap, Cost::ExileAnyNumber { filter: ObjectFilter::card_in_graveyard().you_own(), together: vec![] }], vec![TargetSpec::creature()], Effect::Pump { what: Objects::Target(0), power: exiled(), toughness: exiled() }).with_text("{T}, Exile any number of cards from your graveyard: Target creature gets -X/-X until end of turn, where X is the number of cards exiled this way."))
}
