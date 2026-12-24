use crate::ids::WU_SPY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wu Spy: When this creature enters, look at the top two cards of target player's library. Put one of them into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WU_SPY, "Wu Spy", "{1}{U}", &["Human", "Soldier", "Rogue"], 1, 1).with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::player()], Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::TopOfLibraryOf { of: PlayerRef::Target(0), count: 2 }, filter: ObjectFilter::card_in_library(), min: 1, max: 1, destination: CardDestination::Graveyard, rest: RestDestination::Stay, together: vec![] }).with_text("When this creature enters, look at the top two cards of target player's library. Put one of them into their graveyard."))
}
