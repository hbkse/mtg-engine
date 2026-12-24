use crate::ids::INVASION_OF_FIORA_MARCHESA_RESOLUTE_MONARCH;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Invasion of Fiora: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, choose one or both —
// • Destroy all legendary creatures.
// • Destroy all nonlegendary creatures.
// // Marchesa, Resolute Monarch: Menace, deathtouch
// Whenever Marchesa attacks, remove all counters from up to one target permanent.
// At the beginning of your upkeep, if you haven't been dealt combat damage since your last turn, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_FIORA_MARCHESA_RESOLUTE_MONARCH,
        "Invasion of Fiora",
        "{4}{B}{B}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            2,
            vec![
                (
                    vec![],
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::creature().supertype(Supertype::Legendary),
                    )),
                ),
                (
                    vec![],
                    Effect::Destroy(Objects::Matching(
                        ObjectFilter::creature().not_supertype(Supertype::Legendary),
                    )),
                ),
            ],
        )
        .choosing_at_least(1)
        .with_text("When this Siege enters, choose one or both —\n• Destroy all legendary creatures.\n• Destroy all nonlegendary creatures."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_FIORA_MARCHESA_RESOLUTE_MONARCH,
            "Marchesa, Resolute Monarch",
            "",
            &["Human", "Noble"],
            3,
            6,
        )
        .legendary()
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Menace, Deathtouch])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::permanent()).optional()],
                Effect::RemoveAllCounters(Objects::Target(0)),
            )
            .with_text(
                "Whenever Marchesa attacks, remove all counters from up to one target permanent.",
            ),
        )
        .with_ability(
            // Rules 500.1 / 603.4: an intervening "if" over every event
            // since your most recent turn ended.
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::Not(Box::new(Condition::Happened {
                    event: EventFilter::new(EventKind::RecipientDealtDamage)
                        .by(Who::You)
                        .with(EventPredicate::Combat(true)),
                    window: Window::SinceYourLastTurn,
                })),
                vec![],
                Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(1),
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(1),
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, if you haven't been dealt combat damage since your last turn, you draw a card and you lose 1 life."),
        ),
    )
}
