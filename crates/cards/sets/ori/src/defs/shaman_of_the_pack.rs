use crate::helpers::*;
use crate::ids::SHAMAN_OF_THE_PACK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shaman of the Pack: When this creature enters, target opponent loses life equal to the number of Elves you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAMAN_OF_THE_PACK,
        "Shaman of the Pack",
        "{1}{B}{G}",
        &["Elf", "Shaman"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::LoseLife {
                player: PlayerRef::Target(0),
                amount: count(ObjectFilter::permanent().subtype("Elf").you_control()),
            },
        )
        .with_text("When this creature enters, target opponent loses life equal to the number of Elves you control."),
    )
}
