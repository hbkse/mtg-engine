use crate::ids::DEATHGAZER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Deathgazer: Whenever this creature blocks or becomes blocked by a nonblack creature, destroy that creature at end of combat.
// Rules 509.3b / 509.3d / 509.3f: once for each nonblack creature it blocks
// or is blocked by; 511.2: a delayed trigger following that creature.
pub fn card() -> CardDefinition {
    let nonblack = ObjectFilter::creature().not_color(Color::Black);
    CardDefinition::creature(DEATHGAZER, "Deathgazer", "{3}{B}", &["Lizard"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::Blocks {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    blocked: Some(nonblack.clone()),
                },
                Trigger::BecomesBlocked {
                    what: ObjectFilter::attached_self(),
                    each_creature: true,
                    by: Some(nonblack),
                },
            ]),
            vec![],
            Effect::delayed(DelayedAt::EndOfCombat, Effect::Destroy(Objects::Triggering)),
        )
        .with_text("Whenever this creature blocks or becomes blocked by a nonblack creature, destroy that creature at end of combat."),
    )
}
