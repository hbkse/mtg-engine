use crate::ids::BALSHAN_BEGUILER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Balshan Beguiler: Whenever this creature deals combat damage to a player, that player reveals the top two cards of their library. You choose one of those cards and put it into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALSHAN_BEGUILER, "Balshan Beguiler", "{2}{U}", &["Human", "Wizard"], 1, 1)
    .with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::seq(vec![
  Effect::Reveal(Objects::TopOfLibrary { of: PlayerRef::Triggering, count: Box::new(Amount::Fixed(2)) }),
  Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::TopOfLibraryOf { of: PlayerRef::Triggering, count: 2 }, filter: ObjectFilter::card_in_library(), min: 1, max: 1, destination: CardDestination::Graveyard, rest: RestDestination::Stay, together: vec![] },
  ])).with_text("Whenever this creature deals combat damage to a player, that player reveals the top two cards of their library. You choose one of those cards and put it into their graveyard."))
}
