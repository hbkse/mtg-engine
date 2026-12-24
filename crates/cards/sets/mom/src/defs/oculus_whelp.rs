use crate::helpers::*;
use crate::ids::OCULUS_WHELP;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Oculus Whelp: Flying
// As long as you control a transformed permanent, this creature has "When this creature dies, draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OCULUS_WHELP,
        "Oculus Whelp",
        "{3}{U}",
        &["Phyrexian", "Dragon"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 701.27h: a permanent with its back face up.
    .with_ability(Ability::as_long_as(
        you_control_one(ObjectFilter::permanent().you_control().transformed()),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(
                Ability::when_dies(Effect::draw(1))
                    .with_text("When this creature dies, draw a card."),
            ),
        },
    ))
}
