use crate::helpers::*;
use crate::ids::HIGURE_THE_STILL_WIND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Higure, the Still Wind: Ninjutsu {2}{U}{U} ({2}{U}{U}, Return an unblocked attacker you control to hand: Put this card onto the battlefield from your hand tapped and attacking.)
// Whenever Higure deals combat damage to a player, you may search your library for a Ninja card, reveal it, put it into your hand, then shuffle.
// {2}: Target Ninja creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HIGURE_THE_STILL_WIND, "Higure, the Still Wind", "{3}{U}{U}", &["Human", "Ninja"], 3, 4)
.legendary()
.with_ability(Ability::ninjutsu("{2}{U}{U}"))
.with_ability(Ability::triggered(Trigger::this_deals_combat_damage_to_player(), vec![], Effect::Optional { effect: Box::new(Effect::search_library(ObjectFilter::card_in_library().subtype("Ninja"), 1, CardDestination::Hand)) }).with_text("Whenever Higure deals combat damage to a player, you may search your library for a Ninja card, reveal it, put it into your hand, then shuffle."))
.with_ability(Ability::activated(vec![mana("{2}")], vec![TargetSpec::object(ObjectFilter::creature().subtype("Ninja"))], Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked)).with_text("{2}: Target Ninja creature can't be blocked this turn."))
}
