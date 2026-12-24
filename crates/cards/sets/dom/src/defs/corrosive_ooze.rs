use crate::ids::CORROSIVE_OOZE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Corrosive Ooze: Whenever this creature blocks or becomes blocked by an equipped creature, destroy all Equipment attached to that creature at end of combat.
pub fn card() -> CardDefinition {
    let equipped = ObjectFilter::creature().equipped(true);
    // Rules 603.7c / 603.10a: the Equipment attached to it, or that was
    // attached to it if it left.
    let host = || ObjectFilter::in_zone(FilterZone::Any).with(Predicate::Is(Objects::Triggering));
    CardDefinition::creature(CORROSIVE_OOZE, "Corrosive Ooze", "{1}{G}", &["Ooze"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        blocked: Some(equipped.clone()),
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        by: Some(equipped),
                    },
                ]),
                vec![],
                Effect::delayed(
                    DelayedAt::EndOfCombat,
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::permanent().subtype("Equipment").any_of(vec![
                            ObjectFilter::permanent().attached_to(host()),
                            ObjectFilter::permanent().was_attached_to(host()),
                        ]),
                    )),
                ),
            )
            .with_text("Whenever this creature blocks or becomes blocked by an equipped creature, destroy all Equipment attached to that creature at end of combat."),
        )
}
