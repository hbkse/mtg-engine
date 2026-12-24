use crate::ids::SWANS_OF_BRYN_ARGOLL;
use mtg_engine_core::ability::{Ability, Keyword::*, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Swans of Bryn Argoll: Flying
// If a source would deal damage to this creature, prevent that damage. The source's controller draws cards equal to the damage prevented this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SWANS_OF_BRYN_ARGOLL,
        "Swans of Bryn Argoll",
        "{2}{W/U}{W/U}",
        &["Bird", "Spirit"],
        4,
        3,
    )
    .with_keywords(&[Flying])
    // Rules 615.1a / 615.5: each source's damage; the source is
    // what the event was about.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        to_player: None,
        from: Some(ObjectFilter::in_zone(FilterZone::Any)),
        amount: PreventionAmount::All,
        then: Some(Box::new(Effect::DrawCards {
            player: PlayerRef::ControllerOf(That::Triggering),
            count: Amount::PreventedThisWay,
        })),
    }))
}
