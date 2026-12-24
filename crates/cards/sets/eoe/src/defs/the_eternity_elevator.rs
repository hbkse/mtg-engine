use crate::helpers::*;
use crate::ids::THE_ETERNITY_ELEVATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::mechanics::station::charge;

// The Eternity Elevator: {T}: Add {C}{C}{C}.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery.)
// 20+ | {T}: Add X mana of any one color, where X is the number of charge counters on The Eternity Elevator.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_ETERNITY_ELEVATOR, "The Eternity Elevator", "{5}")
        .legendary()
        .with_subtypes(&["Spacecraft"])
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![
            Colorless, Colorless, Colorless,
        ]))))
        .with_ability(Ability::station())
        .station_symbol(
            20,
            vec![tap_mana_ability(Effect::produce(
                ManaProduce::ChoiceCounted {
                    options: ANY_COLOR.to_vec(),
                    count: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(charge()),
                    },
                },
            ))],
            false,
        )
}
