use crate::ids::MAUSOLEUM_TURNKEY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mausoleum Turnkey: When this creature enters, return target creature card of an opponent's choice from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAUSOLEUM_TURNKEY,
        "Mausoleum Turnkey",
        "{3}{B}",
        &["Ogre", "Rogue"],
        3,
        2,
    )
    .with_ability(
        // Rules 603.3d / 115.1: an opponent chooses the target; "your
        // graveyard" is still this ability's controller's.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .targets_chosen_by(PlayerRef::EachOpponent)
        .with_text("When this creature enters, return target creature card of an opponent's choice from your graveyard to your hand."),
    )
}
