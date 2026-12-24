use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_CANDELABRA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Magus of the Candelabra: {X}, {T}: Untap X target lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_CANDELABRA,
        "Magus of the Candelabra",
        "{G}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Mana(cost("{X}")), Cost::Tap],
            // Rule 601.2c / 602.2b: exactly X targets, X announced first.
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land))
                    .exactly(Amount::X),
            ],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("{X}, {T}: Untap X target lands."),
    )
}
