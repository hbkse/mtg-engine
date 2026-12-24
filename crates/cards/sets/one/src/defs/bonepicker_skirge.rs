use crate::helpers::*;
use crate::ids::BONEPICKER_SKIRGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Bonepicker Skirge: Flying
// Corrupted — As long as an opponent has three or more poison counters, this creature has deathtouch and lifelink.
pub fn card() -> CardDefinition {
    let grant = |keyword| {
        self_static(
            corrupted(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::creature(
        BONEPICKER_SKIRGE,
        "Bonepicker Skirge",
        "{2}{B}",
        &["Phyrexian", "Imp"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(grant(Keyword::Deathtouch))
    .with_ability(grant(Keyword::Lifelink))
}
