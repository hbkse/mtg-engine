use crate::helpers::*;
use crate::ids::INAME_AS_ONE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::event::Window;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::TargetSpec;

// Iname as One: When Iname as One enters, if you cast it from your hand, you may search your library for a Spirit permanent card, put it onto the battlefield, then shuffle.
// When Iname as One dies, you may exile it. If you do, return target Spirit permanent card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INAME_AS_ONE, "Iname as One", "{8}{B}{B}{G}{G}", &["Spirit"], 8, 8)
.legendary()
.with_ability(Ability::triggered_if(Trigger::this_enters(), Condition::CastFromHand, vec![], Effect::Optional { effect: Box::new(Effect::search_library(permanent_card(FilterZone::Library).subtype("Spirit"), 1, CardDestination::Battlefield)) }).with_text("When Iname as One enters, if you cast it from your hand, you may search your library for a Spirit permanent card, put it onto the battlefield, then shuffle."))
.with_ability(Ability::triggered(Trigger::this_dies(), vec![TargetSpec::object(permanent_card(FilterZone::Graveyard).subtype("Spirit").you_own())], Effect::Optional { effect: Box::new(Effect::seq(vec![
    Effect::exile(Objects::This),
    // "If you do": it was exiled by this resolution.
    Effect::when(Condition::AmountAtLeast { amount: Amount::CountEvents { event: EventFilter::new(EventKind::ZoneChange).to(FilterZone::Exile), window: Window::ThisResolution }, n: 1 }, Effect::put_onto_battlefield(Objects::Target(0))),
])) }).with_text("When Iname as One dies, you may exile it. If you do, return target Spirit permanent card from your graveyard to the battlefield."))
}
