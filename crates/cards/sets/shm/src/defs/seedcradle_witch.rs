use crate::helpers::*;
use crate::ids::SEEDCRADLE_WITCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Seedcradle Witch: {2}{G}{W}: Target creature gets +3/+3 until end of turn. Untap that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEEDCRADLE_WITCH,
        "Seedcradle Witch",
        "{G/W}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}{W}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, 3, 3),
                Effect::Untap(Objects::Target(0)),
            ]),
        )
        .with_text("{2}{G}{W}: Target creature gets +3/+3 until end of turn. Untap that creature."),
    )
}
