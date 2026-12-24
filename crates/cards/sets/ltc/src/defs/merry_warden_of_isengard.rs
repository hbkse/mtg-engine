use crate::helpers::*;
use crate::ids::MERRY_WARDEN_OF_ISENGARD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Merry, Warden of Isengard: Partner with Pippin, Warden of Isengard (When this creature enters, target player may put Pippin into their hand from their library, then shuffle.)
// Whenever one or more artifacts you control enter, create a 1/1 white Soldier creature token with lifelink. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    let artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::creature(MERRY_WARDEN_OF_ISENGARD, "Merry, Warden of Isengard", "{1}{G}{W}", &["Halfling", "Advisor"], 1, 4).legendary().with_keywords(&[Keyword::Partner]).with_ability(
    // Rule 702.124j: "target player may search their library for a card
    // named [name], reveal it, put it into their hand, then shuffle"; the
    // rest matters only in Commander.
    Ability::triggered(Trigger::this_enters(), vec![TargetSpec::player()], Effect::ForEachPlayer {
        players: PlayerRef::Target(0),
        effect: Box::new(Effect::Optional { effect: Box::new(Effect::seq(vec![
            Effect::search_library(ObjectFilter::card_in_library().named("Pippin, Warden of Isengard"), 1, CardDestination::Hand).named("found"),
            Effect::Reveal(Objects::named("found")),
        ])) }),
    }).with_text("Partner with Pippin, Warden of Isengard (When this creature enters, target player may put Pippin into their hand from their library, then shuffle.)"))
.with_ability(Ability::triggered_once_per_turn(Trigger::OneOrMore(EventFilter::enters(artifacts())), vec![], Effect::create_tokens(token("ltc", token_ids::SOLDIER_1_1_WHITE_LIFELINK), 1)).with_text("Whenever one or more artifacts you control enter, create a 1/1 white Soldier creature token with lifelink. This ability triggers only once each turn."))
}
