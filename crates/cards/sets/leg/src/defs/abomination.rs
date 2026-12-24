use crate::ids::ABOMINATION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Abomination: Whenever this creature blocks or becomes blocked by a green or white creature, destroy that creature at end of combat.
// Rules 509.3b / 509.3d / 509.3f: once for each green or white creature it
// blocks or is blocked by; 511.2: a delayed trigger following that creature.
pub fn card() -> CardDefinition {
    let green_or_white = ObjectFilter::creature()
        .color(Color::Green)
        .color(Color::White);
    CardDefinition::creature(ABOMINATION, "Abomination", "{3}{B}{B}", &["Horror"], 2, 6)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        blocked: Some(green_or_white.clone()),
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        by: Some(green_or_white),
                    },
                ]),
                vec![],
                Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
            )
            .with_text("Whenever this creature blocks or becomes blocked by a green or white creature, destroy that creature at end of combat."),
        )
}
