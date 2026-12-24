use crate::ids::CLOUD_SPRITE;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Cloud Sprite: Flying (This creature can't be blocked except by creatures with flying or reach.)
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CLOUD_SPRITE, "Cloud Sprite", "{U}", &["Faerie"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
        }))
}
