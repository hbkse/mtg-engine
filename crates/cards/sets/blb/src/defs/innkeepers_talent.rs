use crate::helpers::*;
use crate::ids::INNKEEPERS_TALENT;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Innkeeper's Talent: (Gain the next level as a sorcery to add its ability.)
// At the beginning of combat on your turn, put a +1/+1 counter on target creature you control.
// {G}: Level 2
// Permanents you control with counters on them have ward {1}.
// {3}{G}: Level 3
// If you would put one or more counters on a permanent or player, put twice that many of each of those kinds of counters on that permanent or player instead.
pub fn card() -> CardDefinition {
    CardDefinition::class(INNKEEPERS_TALENT, "Innkeeper's Talent", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(creatures_you_control())],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("At the beginning of combat on your turn, put a +1/+1 counter on target creature you control."),
        )
        .class_level(
            2,
            "{G}",
            vec![Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::permanent().you_control().with_any_counter(),
                ability: Box::new(Ability::ward("{1}", 0)),
            })],
        )
        .class_level(
            3,
            "{3}{G}",
            // Rules 614.1a / 122.6: counters you put on any permanent or
            // player (a player's are poison counters, 122.1f).
            vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::counters_put(ObjectFilter::permanent(), None, Who::You)
                    .or_players(Who::Any),
                instead: Instead::Double,
            })],
        )
}
