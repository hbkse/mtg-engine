use crate::helpers::*;
use crate::ids::BADGERMOLE_CUB;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Badgermole Cub: When this creature enters, earthbend 1. (Target land you control becomes a 0/0 creature with haste that's still a land. Put a +1/+1 counter on it. When it dies or is exiled, return it to the battlefield tapped.)
// Whenever you tap a creature for mana, add an additional {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BADGERMOLE_CUB,
        "Badgermole Cub",
        "{1}{G}",
        &["Badger", "Mole"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![land_you_control()],
            Effect::earthbend(0, 1),
        )
        .with_text("When this creature enters, earthbend 1."),
    )
    // Rule 605.1b: a triggered mana ability, resolving at once.
    .with_ability(
        Ability::triggered(
            Trigger::TappedForMana(creatures_you_control()),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green])),
        )
        .with_text("Whenever you tap a creature for mana, add an additional {G}."),
    )
}
