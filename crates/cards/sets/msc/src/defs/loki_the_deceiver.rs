use crate::ids::LOKI_THE_DECEIVER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Loki, the Deceiver: Whenever Loki attacks, create a tapped and attacking token that's a copy of another target Villain you control, except it isn't legendary and it's an Illusion in addition to its other types. Sacrifice that token at the beginning of the next end step.
// Whenever one or more Villains you control deal combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOKI_THE_DECEIVER,
        "Loki, the Deceiver",
        "{1}{U}{B}{R}",
        &["God", "Sorcerer", "Villain"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Villain")
                    .you_control()
                    .other(),
            )],
            Effect::seq(vec![
                Effect::CreateTokenCopies {
                    of: Objects::Target(0),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions {
                        not_legendary: true,
                        add_subtypes: vec!["Illusion".into()],
                        ..Default::default()
                    },
                    tapped: true,
                    attached_to: None,
                }
                .named("created"),
                // Rule 508.4: it enters attacking.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::sacrifice(Objects::named("created")),
                ),
            ]),
        )
        .with_text("Whenever Loki attacks, create a tapped and attacking token that's a copy of another target Villain you control, except it isn't legendary and it's an Illusion in addition to its other types. Sacrifice that token at the beginning of the next end step."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(ObjectFilter::permanent().subtype("Villain").you_control()),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more Villains you control deal combat damage to a player, draw a card."),
    )
}
