use crate::helpers::*;
use crate::ids::NOBLE_HERITAGE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Noble Heritage: Commander creatures you own have "When this creature enters and at the beginning of your upkeep, each player may put two +1/+1 counters on a creature they control. For each opponent who does, you gain protection from that player until your next turn." (You can't be targeted, dealt damage, or enchanted by anything controlled by that player.)
pub fn card() -> CardDefinition {
    let theirs = || ObjectFilter::creature().controlled_by_that_player();
    background(NOBLE_HERITAGE, "Noble Heritage", "{1}{W}").with_ability(commander_creatures_have(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::your_upkeep()]),
            vec![],
            Effect::seq(vec![
                // Rule 101.4: each player chooses in turn, before any counters.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: theirs(),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                // Rule 122.6: each player puts their own.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::performed_by(
                        PlayerRef::ThatPlayer,
                        plus_one(
                            Objects::Matching(theirs().among(Objects::named("chosen"))),
                            2,
                        ),
                    )),
                },
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::when(
                        Condition::Happened {
                            event: EventFilter::new(EventKind::CountersPut)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        },
                        // Rule 702.16k.
                        Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                            Ability::Static(StaticAbility::you_have(Ability::ProtectionFrom(
                                ObjectFilter::in_zone(FilterZone::Any).controlled_by_that_player(),
                            ))),
                        ]))),
                    )),
                },
            ]),
        )
        .with_text("When this creature enters and at the beginning of your upkeep, each player may put two +1/+1 counters on a creature they control. For each opponent who does, you gain protection from that player until your next turn."),
    ))
}
