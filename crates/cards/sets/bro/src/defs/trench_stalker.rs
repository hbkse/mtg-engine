use crate::helpers::*;
use crate::ids::TRENCH_STALKER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Trench Stalker: As long as you've drawn two or more cards this turn, this creature has deathtouch and lifelink.
pub fn card() -> CardDefinition {
    let grant = |keyword| {
        self_static(
            drawn_two_this_turn(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::creature(
        TRENCH_STALKER,
        "Trench Stalker",
        "{4}{B}",
        &["Beast", "Horror"],
        4,
        5,
    )
    .with_ability(grant(Keyword::Deathtouch))
    .with_ability(grant(Keyword::Lifelink))
}
