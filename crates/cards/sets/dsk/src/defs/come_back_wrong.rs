use crate::ids::COME_BACK_WRONG;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Come Back Wrong: Destroy target creature. If a creature card is put into a graveyard this way, return it to the battlefield under your control. Sacrifice it at the beginning of your next end step.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COME_BACK_WRONG, "Come Back Wrong", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)).named("destroyed"),
            // Rule 608.2c: only if a creature card actually went to a graveyard.
            Effect::when(
                Condition::Matches {
                    what: Objects::named("destroyed"),
                    filter: ObjectFilter::in_zone(FilterZone::Graveyard).with(
                        mtg_engine_core::target::Predicate::Type(vec![
                            mtg_engine_core::card::CardType::Creature,
                        ]),
                    ),
                },
                Effect::seq(vec![
                    Effect::PutOntoBattlefield {
                        what: Objects::named("destroyed"),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }
                    .named("entered"),
                    // Rule 603.7c: the delayed trigger follows the returned
                    // permanent, after the spell's one target.
                    Effect::delayed(
                        DelayedAt::NextTime(Box::new(Trigger::your_end_step())),
                        Effect::sacrifice(Objects::named("entered")),
                    ),
                ]),
            ),
        ]),
    )
}
