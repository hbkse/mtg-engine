use crate::helpers::*;
use crate::ids::TIDEWALKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Tidewalker: This creature enters with a time counter on it for each Island you control.
// Vanishing (At the beginning of your upkeep, remove a time counter from this creature. When the last is removed, sacrifice it.)
// Tidewalker's power and toughness are each equal to the number of time counters on it.
pub fn card() -> CardDefinition {
    let time = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::time()),
    };
    CardDefinition::creature(TIDEWALKER, "Tidewalker", "{2}{U}", &["Elemental"], 0, 0)
        .star_pt(true, true)
        // Rule 614.1c.
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::time(),
            count: count(ObjectFilter::permanent().subtype("Island").you_control()),
            condition: None,
        }))
        .vanishing(None)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: time(),
                toughness: time(),
            },
        ))
}
