use crate::helpers::*;
use crate::ids::EMERIA_CAPTAIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Emeria Captain: Flying, vigilance
// When this creature enters, put a +1/+1 counter on it for each creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMERIA_CAPTAIN,
        "Emeria Captain",
        "{3}{W}",
        &["Angel", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: party_size(),
        })
        .with_text(
            "When this creature enters, put a +1/+1 counter on it for each creature in your party.",
        ),
    )
}
