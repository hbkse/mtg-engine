use crate::helpers::*;
use crate::ids::IMARYLL_ELFHAME_ELITE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Imaryll, Elfhame Elite: Whenever Imaryll attacks, it gets +X/+X until end of turn, where X is the number of other Elves you control.
// You may have Imaryll assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    let elves = || {
        count(
            ObjectFilter::permanent()
                .subtype("Elf")
                .you_control()
                .other(),
        )
    };
    CardDefinition::creature(
        IMARYLL_ELFHAME_ELITE,
        "Imaryll, Elfhame Elite",
        "{2}{G}{G}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::This,
            power: elves(),
            toughness: elves(),
        })
        .with_text("Whenever Imaryll attacks, it gets +X/+X until end of turn, where X is the number of other Elves you control."),
    )
    .with_ability(assigns_damage_as_though_unblocked())
}
