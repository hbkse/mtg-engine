use crate::helpers::*;
use crate::ids::GALADHRIM_BRIGADE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Galadhrim Brigade: Squad {1}{G} (As an additional cost to cast this spell, you may pay {1}{G} any number of times. When this creature enters, create that many tokens that are copies of it.)
// Other Elves you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALADHRIM_BRIGADE,
        "Galadhrim Brigade",
        "{2}{G}",
        &["Elf", "Soldier"],
        2,
        2,
    )
    .squad("{1}{G}")
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Elf")
            .you_control()
            .other(),
        1,
        1,
    ))
}
