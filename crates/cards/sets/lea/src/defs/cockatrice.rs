use crate::ids::COCKATRICE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Cockatrice: Flying
// Whenever this creature blocks or becomes blocked by a non-Wall creature, destroy that creature at end of combat.
// Rules 509.3b / 509.3d / 509.3f: once for each non-Wall creature it blocks
// or is blocked by; 511.2: a delayed trigger following that creature.
pub fn card() -> CardDefinition {
    let non_wall = ObjectFilter::creature().not_subtype("Wall");
    CardDefinition::creature(COCKATRICE, "Cockatrice", "{3}{G}{G}", &["Cockatrice"], 2, 4)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        blocked: Some(non_wall.clone()),
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        by: Some(non_wall),
                    },
                ]),
                vec![],
                Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
            )
            .with_text("Whenever this creature blocks or becomes blocked by a non-Wall creature, destroy that creature at end of combat."),
        )
}
