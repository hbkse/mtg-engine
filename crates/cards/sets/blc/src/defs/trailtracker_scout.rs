use crate::helpers::*;
use crate::ids::TRAILTRACKER_SCOUT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Trailtracker Scout: {T}: Add one mana of any color.
// Whenever you expend 8, return up to one target permanent card from your graveyard to your hand. (You expend 8 as you spend your eighth total mana to cast spells during a turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAILTRACKER_SCOUT,
        "Trailtracker Scout",
        "{1}{G}",
        &["Raccoon", "Scout"],
        1,
        3,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
    .with_ability(
        Ability::triggered(
            Trigger::expend(Who::You, 8),
            vec![TargetSpec::object(permanent_card(FilterZone::Graveyard).you_control()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever you expend 8, return up to one target permanent card from your graveyard to your hand."),
    )
}
