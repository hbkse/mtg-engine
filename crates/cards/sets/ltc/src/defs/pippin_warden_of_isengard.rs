use crate::helpers::*;
use crate::ids::PIPPIN_WARDEN_OF_ISENGARD;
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

// Pippin, Warden of Isengard: Partner with Merry, Warden of Isengard (When this creature enters, target player may put Merry into their hand from their library, then shuffle.)
// {1}, {T}: Create a Food token.
// {T}, Sacrifice four Foods: Other creatures you control get +3/+3 and gain haste until end of turn. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let food = || Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Food").you_control());
    let others = || Objects::Matching(creatures_you_control().other());
    CardDefinition::creature(PIPPIN_WARDEN_OF_ISENGARD, "Pippin, Warden of Isengard", "{B}{G}", &["Halfling", "Advisor"], 2, 2).legendary().with_keywords(&[Keyword::Partner]).with_ability(
    // Rule 702.124j: "target player may search their library for a card
    // named [name], reveal it, put it into their hand, then shuffle"; the
    // rest matters only in Commander.
    Ability::triggered(Trigger::this_enters(), vec![TargetSpec::player()], Effect::ForEachPlayer {
        players: PlayerRef::Target(0),
        effect: Box::new(Effect::Optional { effect: Box::new(Effect::seq(vec![
            Effect::search_library(ObjectFilter::card_in_library().named("Merry, Warden of Isengard"), 1, CardDestination::Hand).named("found"),
            Effect::Reveal(Objects::named("found")),
        ])) }),
    }).with_text("Partner with Merry, Warden of Isengard (When this creature enters, target player may put Merry into their hand from their library, then shuffle.)"))
.with_ability(Ability::activated(vec![mana("{1}"), Cost::Tap], vec![], Effect::create_tokens(token("ltc", token_ids::FOOD), 1)).with_text("{1}, {T}: Create a Food token."))
.with_ability(Ability::activated(vec![Cost::Tap, food(), food(), food(), food()], vec![], Effect::seq(vec![
    Effect::Pump { what: others(), power: Amount::Fixed(3), toughness: Amount::Fixed(3) },
    Effect::gain_keyword(others(), Keyword::Haste),
])).activate_only_as_sorcery().with_text("{T}, Sacrifice four Foods: Other creatures you control get +3/+3 and gain haste until end of turn. Activate only as a sorcery."))
}
