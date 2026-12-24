use crate::helpers::*;
use crate::ids::RHYS_THE_EXILED;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Rhys the Exiled: Whenever Rhys attacks, you gain 1 life for each Elf you control.
// {B}, Sacrifice an Elf: Regenerate Rhys.
pub fn card() -> CardDefinition {
    // Rule 109.2: any Elf permanent.
    let elves = || ObjectFilter::permanent().subtype("Elf").you_control();
    CardDefinition::creature(
        RHYS_THE_EXILED,
        "Rhys the Exiled",
        "{2}{G}",
        &["Elf", "Warrior"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: count(elves()),
            },
        )
        .with_text("Whenever Rhys attacks, you gain 1 life for each Elf you control."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}"), Cost::SacrificeMatching(elves())],
            vec![],
            Effect::regenerate(Objects::This),
        )
        .with_text("{B}, Sacrifice an Elf: Regenerate Rhys."),
    )
}
