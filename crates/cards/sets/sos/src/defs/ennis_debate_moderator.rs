use crate::ids::ENNIS_DEBATE_MODERATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Ennis, Debate Moderator: When Ennis enters, exile up to one other target creature you control. Return that card to the battlefield under its owner's control at the beginning of the next end step.
// At the beginning of your end step, if one or more cards were put into exile this turn, put a +1/+1 counter on Ennis.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ENNIS_DEBATE_MODERATOR, "Ennis, Debate Moderator", "{1}{W}", &["Human", "Cleric"], 1, 1)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control().other().optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    // "That card": the target, as the card it became
                    // in exile (603.7c).
                    Effect::Delayed {
                        at: DelayedAt::NextEndStep,
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: true,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }), targets: vec![], this_turn: false,
                    },
                ]),
            )
            .with_text("When Ennis enters, exile up to one other target creature you control. Return that card to the battlefield under its owner's control at the beginning of the next end step."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                // Cards: not tokens (rule 108.2).
                Condition::happened_this_turn(
                    EventFilter::new(EventKind::ZoneChange)
                        .to(FilterZone::Exile)
                        .object(ObjectFilter::in_zone(FilterZone::Any).token(false)),
                ),
                vec![],
                Effect::plus_one_counters_on_self(1),
            )
            .with_text("At the beginning of your end step, if one or more cards were put into exile this turn, put a +1/+1 counter on Ennis."),
        )
}
