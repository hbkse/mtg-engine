use crate::helpers::*;
use crate::ids::FOGGY_SWAMP_HUNTERS;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Foggy Swamp Hunters: As long as you've drawn two or more cards this turn, this creature has lifelink and menace. (It can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    let has = |keyword| {
        self_static(
            drawn_two_this_turn(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::creature(
        FOGGY_SWAMP_HUNTERS,
        "Foggy Swamp Hunters",
        "{3}{B}",
        &["Human", "Ranger", "Ally"],
        3,
        4,
    )
    .with_ability(has(Lifelink))
    .with_ability(has(Menace))
}
