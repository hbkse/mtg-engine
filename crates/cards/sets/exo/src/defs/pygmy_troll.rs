use crate::helpers::*;
use crate::ids::PYGMY_TROLL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Pygmy Troll: Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of turn.
// {G}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PYGMY_TROLL, "Pygmy Troll", "{1}{G}", &["Troll"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: None,
                },
                vec![],
                Effect::pump_self(1, 1),
            )
            .with_text("Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of turn."),
        )
        .with_ability(
            Ability::activated(vec![mana("{G}")], vec![], Effect::regenerate(Objects::This))
                .with_text("{G}: Regenerate this creature."),
        )
}
