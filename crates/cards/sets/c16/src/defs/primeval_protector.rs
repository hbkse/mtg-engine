use crate::helpers::*;
use crate::ids::PRIMEVAL_PROTECTOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Primeval Protector: This spell costs {1} less to cast for each creature your opponents control.
// When this creature enters, put a +1/+1 counter on each other creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIMEVAL_PROTECTOR,
        "Primeval Protector",
        "{10}{G}",
        &["Avatar"],
        10,
        10,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(opponents_creatures()),
        condition: None,
    })
    .with_ability(
        Ability::when_enters(plus_one_counter_on(Objects::Matching(
            creatures_you_control().other(),
        )))
        .with_text(
            "When this creature enters, put a +1/+1 counter on each other creature you control.",
        ),
    )
}
