use crate::ids::ABOROTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Aboroth: Cumulative upkeep—Put a -1/-1 counter on this creature. (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ABOROTH, "Aboroth", "{4}{G}{G}", &["Elemental"], 9, 9).with_ability(
        Ability::cumulative_upkeep_with(
            ResolutionCost::Perform {
                effect: Box::new(Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                }),
                payable: None,
            },
            "Cumulative upkeep—Put a -1/-1 counter on this creature.",
        ),
    )
}
