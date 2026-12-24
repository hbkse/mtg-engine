use crate::ids::GHOST_HOUNDS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Ghost Hounds: Vigilance
// Whenever this creature blocks or becomes blocked by a white creature, this creature gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GHOST_HOUNDS,"Ghost Hounds","{1}{B}",&["Dog","Spirit"],1,1)
.with_keywords(&[Keyword::Vigilance])
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: true, blocked: Some(ObjectFilter::creature().color(Color::White)) }, Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: true, by: Some(ObjectFilter::creature().color(Color::White)) }]), vec![], Effect::gain_keyword(Objects::This, Keyword::FirstStrike)).with_text("Whenever this creature blocks or becomes blocked by a white creature, this creature gains first strike until end of turn."))
}
