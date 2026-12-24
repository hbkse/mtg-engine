use crate::helpers::*;
use crate::ids::BADGERMOLE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Badgermole: When this creature enters, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
// Creatures you control with +1/+1 counters on them have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BADGERMOLE,
        "Badgermole",
        "{4}{G}",
        &["Badger", "Mole"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![land_you_control()],
            Effect::earthbend(0, 2),
        )
        .with_text("When this creature enters, earthbend 2."),
    )
    .with_ability(Ability::grant(
        creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        Trample,
    ))
}
