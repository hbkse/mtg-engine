use crate::ids::VENOM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Venom: Enchant creature
// Whenever enchanted creature blocks or becomes blocked by a non-Wall creature, destroy the other creature at end of combat.
// Rules 509.3b / 509.3d / 509.3f: once for each non-Wall creature it blocks
// or is blocked by; 511.2: "at end of combat" is a delayed trigger following
// that creature (603.7c).
pub fn card() -> CardDefinition {
    let non_wall = ObjectFilter::creature().not_subtype("Wall");
    CardDefinition::aura(VENOM, "Venom", "{1}{G}{G}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached(),
                    each_creature: true,
                    blocked: Some(non_wall.clone()),
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached(),
                    each_creature: true,
                    by: Some(non_wall),
                },
            ]),
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
        )
        .with_text("Whenever enchanted creature blocks or becomes blocked by a non-Wall creature, destroy the other creature at end of combat."),
    )
}
