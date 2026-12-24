use crate::ids::PEARL_LAKE_ANCIENT;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Pearl Lake Ancient: Flash
// This spell can't be countered.
// Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Return three lands you control to their owner's hand: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEARL_LAKE_ANCIENT,
        "Pearl Lake Ancient",
        "{5}{U}{U}",
        &["Leviathan"],
        6,
        7,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_ability(Ability::prowess())
    .with_ability(
        Ability::activated(
            vec![Cost::ReturnMatching {
                filter: ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                count: 3,
            }],
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("Return three lands you control to their owner's hand: Return this creature to its owner's hand."),
    )
}
