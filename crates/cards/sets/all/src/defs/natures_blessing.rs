use crate::helpers::*;
use crate::ids::NATURES_BLESSING;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Nature's Blessing: {G}{W}, Discard a card: Put a +1/+1 counter on target creature or that creature gains banding, first strike, or trample. (This effect lasts indefinitely. Any creatures with banding, and up to one without, can attack in a band. Bands are blocked as a group. If any creatures with banding a player controls are blocking or being blocked by a creature, that player divides that creature's combat damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
pub fn card() -> CardDefinition {
    // The ruling: no duration.
    let gains = |keyword: Keyword| gains_keyword_indefinitely(Objects::Target(0), keyword);
    CardDefinition::enchantment(NATURES_BLESSING, "Nature's Blessing", "{2}{G}{W}").with_ability(Ability::activated(vec![mana("{G}{W}"), Cost::DiscardCard], vec![TargetSpec::creature()], Effect::ChoiceOf(vec![put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1), gains(Keyword::Banding), gains(Keyword::FirstStrike), gains(Keyword::Trample)])).with_text("{G}{W}, Discard a card: Put a +1/+1 counter on target creature or that creature gains banding, first strike, or trample."))
}
