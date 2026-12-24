use crate::helpers::*;
use crate::ids::VALLEY_MIGHTCALLER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Valley Mightcaller: Trample
// Whenever another Frog, Rabbit, Raccoon, or Squirrel you control enters, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALLEY_MIGHTCALLER,
        "Valley Mightcaller",
        "{G}",
        &["Frog", "Warrior"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Frog")
                    .subtype("Rabbit")
                    .subtype("Raccoon")
                    .subtype("Squirrel")
                    .you_control()
                    .other(),
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever another Frog, Rabbit, Raccoon, or Squirrel you control enters, put a +1/+1 counter on this creature."),
    )
}
