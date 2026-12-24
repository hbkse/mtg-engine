use crate::ids::SCRAPSKIN_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Scrapskin Drake: Flying (This creature can't be blocked except by creatures with flying or reach.)
// This creature can block only creatures with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCRAPSKIN_DRAKE,
        "Scrapskin Drake",
        "{2}{U}",
        &["Zombie", "Drake"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::can_block_only(ObjectFilter::creature().with_keyword(Flying)),
    }))
}
