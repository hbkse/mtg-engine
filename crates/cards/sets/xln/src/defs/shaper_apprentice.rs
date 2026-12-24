use crate::helpers::*;
use crate::ids::SHAPER_APPRENTICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Shaper Apprentice: This creature has flying as long as you control another Merfolk.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAPER_APPRENTICE,
        "Shaper Apprentice",
        "{1}{U}",
        &["Merfolk", "Wizard"],
        2,
        1,
    )
    .with_ability(self_static(
        you_control_one(
            ObjectFilter::permanent()
                .subtype("Merfolk")
                .you_control()
                .other(),
        ),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
