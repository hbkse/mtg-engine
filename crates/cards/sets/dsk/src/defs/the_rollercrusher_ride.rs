use crate::helpers::*;
use crate::ids::THE_ROLLERCRUSHER_RIDE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// The Rollercrusher Ride: Delirium — If a source you control would deal noncombat damage to a permanent or player while there are four or more card types among cards in your graveyard, it deals double that damage instead.
// When The Rollercrusher Ride enters, it deals X damage to each of up to X target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        THE_ROLLERCRUSHER_RIDE,
        "The Rollercrusher Ride",
        "{X}{2}{R}",
    )
    .legendary()
    .with_ability(self_static(
        delirium(),
        StaticAbility::Replace {
            event: ProposedEvent::DamageDealt {
                source: ObjectFilter::in_zone(FilterZone::Any).you_control(),
                opponents_only: false,
                to_player: None,
                combat: Some(false),
                to: None,
            },
            instead: Instead::Double,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to_x()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::X,
            },
        )
        .with_text("When The Rollercrusher Ride enters, it deals X damage to each of up to X target creatures."),
    )
}
