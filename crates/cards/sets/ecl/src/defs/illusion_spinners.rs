use crate::helpers::*;
use crate::ids::ILLUSION_SPINNERS;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Illusion Spinners: You may cast this spell as though it had flash if you control a Faerie.
// Flying
// This creature has hexproof as long as it's untapped. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ILLUSION_SPINNERS,
        "Illusion Spinners",
        "{4}{U}",
        &["Faerie", "Wizard"],
        4,
        3,
    )
    // Rule 601.3d.
    .with_ability(Ability::FlashIf(you_control_one(
        ObjectFilter::permanent().you_control().subtype("Faerie"),
    )))
    .with_keywords(&[Flying])
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().tapped(false),
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Hexproof)),
        },
    ))
}
