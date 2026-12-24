use crate::helpers::*;
use crate::ids::EARTHBENDING_STUDENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::Predicate;

// Earthbending Student: When this creature enters, earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
// Land creatures you control have vigilance. (Attacking doesn't cause them to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EARTHBENDING_STUDENT,
        "Earthbending Student",
        "{2}{G}",
        &["Human", "Warrior", "Ally"],
        1,
        3,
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
        creatures_you_control().with(Predicate::Type(vec![CardType::Land])),
        Keyword::Vigilance,
    ))
}
