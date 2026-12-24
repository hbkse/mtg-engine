use crate::ids::UPHILL_BATTLE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Uphill Battle: Creatures played by your opponents enter tapped.
pub fn card() -> CardDefinition {
    // Rule 601.1a: played: cast, or a creature land played.
    CardDefinition::enchantment(UPHILL_BATTLE, "Uphill Battle", "{2}{R}").with_ability(
        Ability::Static(StaticAbility::EntersTapped {
            filter: ObjectFilter::creature().played_by(ControllerFilter::Opponent),
        }),
    )
}
