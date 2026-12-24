use crate::ids::STARFIELD_VOCALIST;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Starfield Vocalist: If a permanent entering the battlefield causes a triggered ability of a permanent you control to trigger, that ability triggers an additional time.
// Warp {1}{U} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARFIELD_VOCALIST,
        "Starfield Vocalist",
        "{3}{U}",
        &["Human", "Bard"],
        3,
        4,
    )
    // Rule 603.2d.
    .with_ability(Ability::Static(StaticAbility::TriggersAdditionalTime {
        sources: ObjectFilter::permanent().you_control(),
        cause: Some(EventFilter::enters(ObjectFilter::permanent())),
    }))
    .with_ability(Ability::warp("{1}{U}"))
}
