use crate::ids::HOT_PURSUIT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ForAsLongAs, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Hot Pursuit: When this enchantment enters, suspect target creature an opponent controls. As long as this enchantment remains on the battlefield, that creature is also goaded.
// At the beginning of combat on your turn, if two or more players have lost the game, gain control of all goaded and/or suspected creatures until end of turn. Untap them. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HOT_PURSUIT, "Hot Pursuit", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().opponent_controls()],
                Effect::seq(vec![
                    Effect::suspect(Objects::Target(0)),
                    // Rule 611.2b: not at all if it has already left.
                    Effect::goaded_for(Objects::Target(0), |goaded| Effect::ForAsLongAs {
                        condition: ForAsLongAs::SourceRemainsOnBattlefield,
                        effect: Box::new(goaded),
                    }),
                ]),
            )
            .with_text("When this enchantment enters, suspect target creature an opponent controls. As long as this enchantment remains on the battlefield, that creature is also goaded."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                Condition::AmountAtLeast {
                    amount: Amount::CountEvents {
                        event: EventFilter::new(EventKind::PlayerLost),
                        window: Window::ThisGame,
                    },
                    n: 2,
                },
                vec![],
                Effect::seq(vec![
                    Effect::call(
                        "them",
                        Objects::Matching(ObjectFilter::creature().any_of(vec![
                            ObjectFilter::creature().goaded(true),
                            ObjectFilter::creature().suspected(true),
                        ])),
                    ),
                    Effect::GainControl {
                        what: Objects::named("them"),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::named("them")),
                    Effect::gain_keyword(Objects::named("them"), Keyword::Haste),
                ]),
            )
            .with_text("At the beginning of combat on your turn, if two or more players have lost the game, gain control of all goaded and/or suspected creatures until end of turn. Untap them. They gain haste until end of turn."),
        )
}
