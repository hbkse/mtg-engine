use crate::ids::SUSTAINING_SPIRIT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;

// Sustaining Spirit: Cumulative upkeep {1}{W} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Damage that would reduce your life total to less than 1 reduces it to 1 instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUSTAINING_SPIRIT,
        "Sustaining Spirit",
        "{1}{W}",
        &["Angel", "Spirit"],
        0,
        3,
    )
    .with_ability(Ability::cumulative_upkeep("{1}{W}"))
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::damage_to_player(Who::You, None, None),
        instead: Instead::ReducesLifeTotalTo(1),
    }))
}
