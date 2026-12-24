use crate::helpers::*;
use crate::ids::TOPOGRAPHY_TRACKER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Topography Tracker: When this creature enters, create a Map token. (It's an artifact with "{1}, {T}, Sacrifice this token: Target creature you control explores. Activate only as a sorcery.")
// If a creature you control would explore, instead it explores, then it explores again.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOPOGRAPHY_TRACKER,
        "Topography Tracker",
        "{2}{G}",
        &["Merfolk", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(create_maps(Amount::Fixed(1)))
            .with_text("When this creature enters, create a Map token."),
    )
    // Rules 614.1a / 701.44a.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Explore {
            what: creatures_you_control(),
        },
        instead: Instead::Double,
    }))
}
