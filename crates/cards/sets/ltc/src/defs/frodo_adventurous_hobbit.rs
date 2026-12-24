use crate::helpers::*;
use crate::ids::FRODO_ADVENTUROUS_HOBBIT;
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

// Frodo, Adventurous Hobbit: Partner with Sam, Loyal Attendant
// Vigilance
// Whenever Frodo attacks, if you gained 3 or more life this turn, the Ring tempts you. Then if Frodo is your Ring-bearer and the Ring has tempted you two or more times this game, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FRODO_ADVENTUROUS_HOBBIT, "Frodo, Adventurous Hobbit", "{W}{B}", &["Halfling", "Scout"], 1, 3).legendary().with_keywords(&[Keyword::Partner]).with_ability(
    // Rule 702.124j: "target player may search their library for a card
    // named [name], reveal it, put it into their hand, then shuffle"; the
    // rest matters only in Commander.
    Ability::triggered(Trigger::this_enters(), vec![TargetSpec::player()], Effect::ForEachPlayer {
        players: PlayerRef::Target(0),
        effect: Box::new(Effect::Optional { effect: Box::new(Effect::seq(vec![
            Effect::search_library(ObjectFilter::card_in_library().named("Sam, Loyal Attendant"), 1, CardDestination::Hand).named("found"),
            Effect::Reveal(Objects::named("found")),
        ])) }),
    }).with_text("Partner with Sam, Loyal Attendant"))
.with_keywords(&[Keyword::Vigilance])
.with_ability(Ability::triggered_if(Trigger::this_attacks(), Condition::AmountAtLeast { amount: Amount::life_gained_this_turn(), n: 3 }, vec![], Effect::seq(vec![
    Effect::ring_tempts_you(),
    Effect::when(Condition::All(vec![
        // Once he has left the battlefield he's nobody's Ring-bearer.
        Condition::AmountAtLeast { amount: count(ObjectFilter::attached_self().you_control().ring_bearer(true)), n: 1 },
        Condition::ring_tempted_you(2),
    ]), Effect::draw(1)),
])).with_text("Whenever Frodo attacks, if you gained 3 or more life this turn, the Ring tempts you. Then if Frodo is your Ring-bearer and the Ring has tempted you two or more times this game, draw a card."))
}
