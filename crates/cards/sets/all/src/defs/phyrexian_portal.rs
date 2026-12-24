use crate::helpers::*;
use crate::ids::PHYREXIAN_PORTAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef,
    RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Phyrexian Portal: {3}: If your library has ten or more cards in it, target opponent looks at the top ten cards of your library and separates them into two face-down piles. Exile one of those piles. Search the other pile for a card, put it into your hand, then shuffle the rest of that pile into your library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PHYREXIAN_PORTAL,"Phyrexian Portal","{3}")
.with_ability(
// Rule 700.3: the opponent makes the piles; you name the one you search,
// which is what's left on top once the other is exiled.
Ability::activated(vec![mana("{3}")], vec![TargetSpec::opponent()], Effect::when(Condition::AmountAtLeast { amount: Amount::Aggregate { over: Objects::Matching(ObjectFilter::card_in_library().you_own()), what: Aggregate::Count }, n: 10 }, Effect::seq(vec![Effect::ChosenBy { chooser: PlayerRef::Target(0), effect: Box::new(Effect::separate_piles(CardSource::TopOfLibrary(10), PlayerRef::Controller, CardDestination::Stay, CardDestination::Exile).face_down_piles()) }.named("pile"), Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::TopOfLibraryAmount(Amount::named("pile")), filter: ObjectFilter::card_in_library(), min: 1, max: 1, destination: CardDestination::Hand, rest: RestDestination::ShuffleLibrary, together: vec![] }]))).with_text("{3}: If your library has ten or more cards in it, target opponent looks at the top ten cards of your library and separates them into two face-down piles. Exile one of those piles. Search the other pile for a card, put it into your hand, then shuffle the rest of that pile into your library."))
}
