use crate::helpers::*;
use crate::ids::NETTLING_CURSE;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Nettling Curse: Enchant creature
// Whenever enchanted creature attacks or blocks, its controller loses 3 life.
// {1}{R}: Enchanted creature attacks this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NETTLING_CURSE,
        "Nettling Curse",
        "{2}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::attacks(ObjectFilter::attached()),
                Trigger::Blocks {
                    what: ObjectFilter::attached(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            lose(3, PlayerRef::ControllerOf(That::Triggering)),
        )
        .with_text("Whenever enchanted creature attacks or blocks, its controller loses 3 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            // Rule 508.1d: a requirement for this turn.
            Effect::restrict(Objects::Attached, Restriction::attacks_this_turn_if_able()),
        )
        .with_text("{1}{R}: Enchanted creature attacks this turn if able."),
    )
}
