use crate::ids::CHITTERING_RATS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Chittering Rats: When this creature enters, target opponent puts a card from their hand on top of their library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHITTERING_RATS, "Chittering Rats", "{1}{B}{B}", &["Rat"], 2, 2)
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::opponent()], Effect::ChooseCards { chooser: PlayerRef::Target(0), from: CardSource::HandOf(PlayerRef::Target(0)), filter: ObjectFilter::card_in_hand(), min: 1, max: 1, destination: CardDestination::TopOfLibrary, rest: RestDestination::Stay, together: vec![] }).with_text("When this creature enters, target opponent puts a card from their hand on top of their library."))
}
