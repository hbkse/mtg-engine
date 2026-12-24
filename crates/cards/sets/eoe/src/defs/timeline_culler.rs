use crate::ids::TIMELINE_CULLER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;

// Timeline Culler: Haste
// You may cast this card from your graveyard using its warp ability.
// Warp—{B}, Pay 2 life. (You may cast this card from your hand or graveyard for its warp cost. If you do, exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIMELINE_CULLER,
        "Timeline Culler",
        "{B}{B}",
        &["Drix", "Warlock"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(Ability::warp_from_graveyard())
    .with_ability(Ability::warp_with("{B}", vec![Cost::PayLife(2)]))
}
