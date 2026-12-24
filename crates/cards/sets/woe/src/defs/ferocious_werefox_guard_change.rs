use crate::helpers::*;
use crate::ids::FEROCIOUS_WEREFOX_GUARD_CHANGE;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Ferocious Werefox: Trample
// // Guard Change: Create a Monster Role token attached to target creature you control. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEROCIOUS_WEREFOX_GUARD_CHANGE,
        "Ferocious Werefox",
        "{3}{G}",
        &["Elf", "Fox", "Warrior"],
        4,
        3,
    )
    .with_keywords(&[Trample])
    .with_adventure(
        CardDefinition::instant(FEROCIOUS_WEREFOX_GUARD_CHANGE, "Guard Change", "{1}{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(creatures_you_control())],
                create_role(token_ids::MONSTER, Objects::Target(0)),
            ),
    )
}
