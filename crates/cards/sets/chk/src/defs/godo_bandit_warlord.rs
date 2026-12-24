use crate::ids::GODO_BANDIT_WARLORD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Godo, Bandit Warlord: When Godo enters, you may search your library for an Equipment card, put it onto the battlefield, then shuffle.
// Whenever Godo attacks for the first time each turn, untap it and all Samurai you control. After this phase, there is an additional combat phase.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GODO_BANDIT_WARLORD, "Godo, Bandit Warlord", "{5}{R}", &["Human", "Barbarian"], 3, 3)
.legendary()
.with_ability(Ability::when_enters(Effect::Optional { effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().subtype("Equipment"), 1, CardDestination::Battlefield)) }).with_text("When Godo enters, you may search your library for an Equipment card, put it onto the battlefield, then shuffle."))
.with_ability(Ability::triggered_once_per_turn(Trigger::this_attacks(), vec![], Effect::seq(vec![Effect::Untap(Objects::Matching(ObjectFilter::permanent().any_of(vec![ObjectFilter::attached_self(), ObjectFilter::permanent().subtype("Samurai").you_control()]))), Effect::additional_combat_phase()])).with_text("Whenever Godo attacks for the first time each turn, untap it and all Samurai you control. After this phase, there is an additional combat phase."))
}
