use crate::helpers::*;
use crate::ids::NATURES_WILL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Nature's Will: Whenever one or more creatures you control deal combat damage to a player, tap all lands that player controls and untap all lands you control.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::enchantment(NATURES_WILL, "Nature's Will", "{2}{G}{G}")
.with_ability(Ability::triggered(Trigger::OneOrMore(EventFilter::player_dealt_damage(Who::Any, Some(true)).source(creatures_you_control())), vec![], Effect::seq(vec![Effect::Tap(Objects::Matching(lands().triggering_player_controls())), Effect::Untap(Objects::Matching(lands().you_control()))])).with_text("Whenever one or more creatures you control deal combat damage to a player, tap all lands that player controls and untap all lands you control."))
}
