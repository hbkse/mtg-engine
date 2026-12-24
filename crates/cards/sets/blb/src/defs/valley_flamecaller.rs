use crate::ids::VALLEY_FLAMECALLER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Valley Flamecaller: If a Lizard, Mouse, Otter, or Raccoon you control would deal damage to a permanent or player, it deals that much damage plus 1 instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VALLEY_FLAMECALLER,
        "Valley Flamecaller",
        "{2}{R}",
        &["Lizard", "Warlock"],
        3,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::DamageDealt {
            source: ObjectFilter::in_zone(FilterZone::Any)
                .you_control()
                .subtype("Lizard")
                .subtype("Mouse")
                .subtype("Otter")
                .subtype("Raccoon"),
            opponents_only: false,
            to_player: None,
            combat: None,
            to: None,
        },
        instead: Instead::Plus(Amount::Fixed(1)),
    }))
}
