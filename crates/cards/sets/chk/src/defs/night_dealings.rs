use crate::helpers::*;
use crate::ids::NIGHT_DEALINGS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::DamageRecipient;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Night Dealings: Whenever a source you control deals damage to another player, put that many theft counters on this enchantment.
// {2}{B}{B}, Remove X theft counters from this enchantment: Search your library for a nonland card with mana value X, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NIGHT_DEALINGS, "Night Dealings", "{2}{B}{B}")
.with_ability(Ability::triggered(Trigger::deals_damage(ObjectFilter::in_zone(FilterZone::Any).you_control(), None, DamageRecipient::Player(Who::Opponent)), vec![],
    Effect::PutCounters { on: Objects::This, counter: named("theft"), count: Amount::EventAmount }).with_text("Whenever a source you control deals damage to another player, put that many theft counters on this enchantment."))
.with_ability(Ability::activated(vec![mana("{2}{B}{B}"), Cost::RemoveXCounters(named("theft"))], vec![],
    Effect::search_library(ObjectFilter::card_in_library().not_type(CardType::Land).mana_value_amount(Amount::X), 1, CardDestination::Hand)).with_text("{2}{B}{B}, Remove X theft counters from this enchantment: Search your library for a nonland card with mana value X, reveal it, put it into your hand, then shuffle."))
}
