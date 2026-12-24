use crate::helpers::*;
use crate::ids::HEADSTRONG_BRUTE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Headstrong Brute: This creature can't block.
// This creature has menace as long as you control another Pirate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEADSTRONG_BRUTE,
        "Headstrong Brute",
        "{2}{R}",
        &["Orc", "Pirate"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(self_static(
        you_control_one(
            ObjectFilter::permanent()
                .subtype("Pirate")
                .you_control()
                .other(),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Menace)),
        },
    ))
}
