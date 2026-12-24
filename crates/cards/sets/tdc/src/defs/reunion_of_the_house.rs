use crate::helpers::*;
use crate::ids::REUNION_OF_THE_HOUSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{TargetSpec, Together};

// Reunion of the House: Return any number of target creature cards with total power 10 or less from your graveyard to the battlefield. Exile Reunion of the House.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REUNION_OF_THE_HOUSE, "Reunion of the House", "{5}{W}{W}").spell(
        vec![
            TargetSpec::object(creature_card_in_your_graveyard())
                .any_number()
                .together(Together::TotalPowerAtMost(Amount::Fixed(10))),
        ],
        Effect::seq(vec![
            Effect::put_onto_battlefield(Objects::EachTarget),
            Effect::exile(Objects::This),
        ]),
    )
}
