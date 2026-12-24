use crate::ids::WALL_OF_GLARE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Wall of Glare: Defender (This creature can't attack.)
// This creature can block any number of creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_GLARE, "Wall of Glare", "{1}{W}", &["Wall"], 0, 5)
        .with_keywords(&[Keyword::Defender])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::BlockAnyNumber,
        }))
}
