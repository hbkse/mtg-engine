use crate::helpers::*;
use crate::ids::SAM_LOYAL_ATTENDANT;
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

// Sam, Loyal Attendant: Partner with Frodo, Adventurous Hobbit (When this creature enters, target player may put Frodo into their hand from their library, then shuffle.)
// At the beginning of combat on your turn, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Activated abilities of Foods you control cost {1} less to activate.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAM_LOYAL_ATTENDANT, "Sam, Loyal Attendant", "{1}{G}{W}", &["Halfling", "Peasant"], 2, 4).legendary().with_keywords(&[Keyword::Partner]).with_ability(
    // Rule 702.124j: "target player may search their library for a card
    // named [name], reveal it, put it into their hand, then shuffle"; the
    // rest matters only in Commander.
    Ability::triggered(Trigger::this_enters(), vec![TargetSpec::player()], Effect::ForEachPlayer {
        players: PlayerRef::Target(0),
        effect: Box::new(Effect::Optional { effect: Box::new(Effect::seq(vec![
            Effect::search_library(ObjectFilter::card_in_library().named("Frodo, Adventurous Hobbit"), 1, CardDestination::Hand).named("found"),
            Effect::Reveal(Objects::named("found")),
        ])) }),
    }).with_text("Partner with Frodo, Adventurous Hobbit (When this creature enters, target player may put Frodo into their hand from their library, then shuffle.)"))
.with_ability(Ability::triggered(Trigger::step_begins(Step::BeginningOfCombat, Who::You), vec![], Effect::create_tokens(token("ltc", token_ids::FOOD), 1)).with_text("At the beginning of combat on your turn, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"))
.with_ability(Ability::Static(StaticAbility::activation_cost_reduction(ObjectFilter::permanent().subtype("Food").you_control(), Amount::Fixed(1))))
}
