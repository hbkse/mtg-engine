use crate::helpers::*;
use crate::ids::DECEIT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Deceit: When this creature enters, if {U}{U} was spent to cast it, return up to one other target nonland permanent to its owner's hand.
// When this creature enters, if {B}{B} was spent to cast it, target opponent reveals their hand. You choose a nonland card from it. That player discards that card.
// Evoke {U/B}{U/B}
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DECEIT,
        "Deceit",
        "{4}{U/B}{U/B}",
        &["Elemental", "Incarnation"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            spent_two(ManaType::Blue),
            vec![TargetSpec::object(nonland_permanent().other()).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, if {U}{U} was spent to cast it, return up to one other target nonland permanent to its owner's hand."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            spent_two(ManaType::Black),
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("When this creature enters, if {B}{B} was spent to cast it, target opponent reveals their hand. You choose a nonland card from it. That player discards that card."),
    )
    .evoke("{U/B}{U/B}")
}
