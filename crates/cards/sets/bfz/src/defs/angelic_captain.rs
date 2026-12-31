use crate::ids::ANGELIC_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Angelic Captain: Flying
// Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking Ally.
pub fn card() -> CardDefinition {
    let others = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .subtype("Ally")
                .attacking()
                .you_control()
                .other(),
        ),
        what: Aggregate::Count,
    };
    CardDefinition::creature(
        ANGELIC_CAPTAIN,
        "Angelic Captain",
        "{3}{R}{W}",
        &["Angel", "Ally"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: others(),
                toughness: others(),
            },
        )
        .with_text("Whenever this creature attacks, it gets +1/+1 until end of turn for each other attacking Ally."),
    )
}
