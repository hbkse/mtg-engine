use crate::helpers::*;
use crate::ids::THE_SPEAR_OF_BASHENGA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// The Spear of Bashenga: When The Spear of Bashenga enters, if there is no monarch, you become the monarch.
// Equipped creature gets +2/+2 and has vigilance.
// Whenever equipped creature attacks the monarch, destroy target tapped nonland permanent that player controls.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(THE_SPEAR_OF_BASHENGA, "The Spear of Bashenga", "{4}{W}", "{2}")
        .legendary()
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::no_monarch(),
                vec![],
                Effect::become_monarch(PlayerRef::Controller),
            )
            .with_text("When The Spear of Bashenga enters, if there is no monarch, you become the monarch."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(
            // "That player" is the monarch, as the target is chosen.
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached().attacking_player(ControllerFilter::Monarch)),
                vec![TargetSpec::object(nonland_permanent().tapped(true).controlled_by(ControllerFilter::DefendingPlayer))],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("Whenever equipped creature attacks the monarch, destroy target tapped nonland permanent that player controls."),
        )
}
