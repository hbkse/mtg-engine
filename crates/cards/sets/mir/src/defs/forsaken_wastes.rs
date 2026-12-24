use crate::helpers::*;
use crate::ids::FORSAKEN_WASTES;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Forsaken Wastes: Players can't gain life.
// At the beginning of each player's upkeep, that player loses 1 life.
// Whenever this enchantment becomes the target of a spell, that spell's controller loses 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FORSAKEN_WASTES, "Forsaken Wastes", "{2}{B}")
        .with_supertype(Supertype::World)
        .with_ability(Ability::Static(StaticAbility::cant_gain_life(Who::Any)))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                lose(1, PlayerRef::ActivePlayer),
            )
            .with_text("At the beginning of each player's upkeep, that player loses 1 life."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Targeted)
                        .object(ObjectFilter::attached_self())
                        .source(ObjectFilter::spell()),
                ),
                vec![],
                lose(5, PlayerRef::Triggering),
            )
            .with_text("Whenever this enchantment becomes the target of a spell, that spell's controller loses 5 life."),
        )
}
