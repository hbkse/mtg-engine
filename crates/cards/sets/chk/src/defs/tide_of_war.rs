use crate::ids::TIDE_OF_WAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::event::EventKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Tide of War: Whenever one or more creatures block, flip a coin. If you win the flip, each blocking creature is sacrificed by its controller. If you lose the flip, each blocked creature is sacrificed by its controller.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TIDE_OF_WAR, "Tide of War", "{4}{R}{R}")
.with_ability(Ability::triggered(Trigger::OneOrMore(EventFilter::new(EventKind::Blocks)), vec![], Effect::flip_coin(
    Some(Effect::its_controller_sacrifices(Objects::Matching(ObjectFilter::creature().is_blocking()))),
    Some(Effect::its_controller_sacrifices(Objects::Matching(ObjectFilter::creature().with(Predicate::Blocked)))),
)).with_text("Whenever one or more creatures block, flip a coin. If you win the flip, each blocking creature is sacrificed by its controller. If you lose the flip, each blocked creature is sacrificed by its controller."))
}
