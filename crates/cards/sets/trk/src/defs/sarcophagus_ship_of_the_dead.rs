use crate::helpers::*;
use crate::ids::SARCOPHAGUS_SHIP_OF_THE_DEAD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Objects};
use mtg_engine_core::mechanics::station::charge;
use mtg_engine_core::target::ObjectFilter;

// Sarcophagus, Ship of the Dead: Other creatures you control get +1/+0.
// Whenever a creature dies, if Sarcophagus isn't a creature, put a charge counter on it.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 10+.)
// 10+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        SARCOPHAGUS_SHIP_OF_THE_DEAD,
        "Sarcophagus, Ship of the Dead",
        "{2}{R}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(4, 4)
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().other(),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::dies(ObjectFilter::creature()),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature(),
            })),
            vec![],
            put_counters(Objects::This, charge(), 1),
        )
        .with_text("Whenever a creature dies, if Sarcophagus isn't a creature, put a charge counter on it."),
    )
    .with_ability(Ability::station())
    .station_symbol(10, vec![Ability::Keyword(Keyword::Flying)], true)
}
