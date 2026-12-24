use crate::helpers::*;
use crate::ids::ENTOURAGE_OF_TREST;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Entourage of Trest: When this creature enters, you become the monarch.
// This creature can block an additional creature each combat as long as you're the monarch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENTOURAGE_OF_TREST,
        "Entourage of Trest",
        "{4}{G}",
        &["Elf", "Soldier"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::become_monarch(PlayerRef::Controller))
            .with_text("When this creature enters, you become the monarch."),
    )
    .with_ability(self_static(
        Condition::you_are_the_monarch(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::block_additional(1),
        },
    ))
}
