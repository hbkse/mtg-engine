use crate::helpers::activated;
use crate::ids::HIGH_PERFECT_MORCANT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// High Perfect Morcant: Whenever High Perfect Morcant or another Elf you control enters, each opponent blights 1. (They each put a -1/-1 counter on a creature they control.)
// Tap three untapped Elves you control: Proliferate. Activate only as a sorcery. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
pub fn card() -> CardDefinition {
    let elves = || ObjectFilter::permanent().subtype("Elf").you_control();
    CardDefinition::creature(
        HIGH_PERFECT_MORCANT,
        "High Perfect Morcant",
        "{2}{B}{G}",
        &["Elf", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::enters(elves().other())]),
            vec![],
            Effect::Blight {
                player: PlayerRef::EachOpponent,
                count: Amount::Fixed(1),
                optional: false,
                then: None,
                otherwise: None,
            },
        )
        .with_text("Whenever High Perfect Morcant or another Elf you control enters, each opponent blights 1."),
    )
    .with_ability(
        activated(
            vec![Cost::tap_matching(elves().tapped(false), 3)],
            vec![],
            Effect::Proliferate,
            true,
            false,
            None,
        )
        .with_text("Tap three untapped Elves you control: Proliferate. Activate only as a sorcery."),
    )
}
