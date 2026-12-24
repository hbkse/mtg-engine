use crate::helpers::*;
use crate::ids::KNUCKLEBONE_WITCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Knucklebone Witch: Whenever a Goblin you control is put into a graveyard from the battlefield, you may put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNUCKLEBONE_WITCH,
        "Knucklebone Witch",
        "{B}",
        &["Goblin", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            // Rule 109.2: any Goblin permanent; judged as it last existed.
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent().subtype("Goblin").you_control(),
                FilterZone::Battlefield,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(plus_one_counter(Objects::This)),
            },
        )
        .with_text("Whenever a Goblin you control is put into a graveyard from the battlefield, you may put a +1/+1 counter on this creature."),
    )
}
