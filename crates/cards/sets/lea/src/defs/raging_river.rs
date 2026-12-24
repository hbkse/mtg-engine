use crate::helpers::*;
use crate::ids::RAGING_RIVER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Raging River: Whenever one or more creatures you control attack, each defending player divides all creatures without flying they control into a "left" pile and a "right" pile. Then, for each attacking creature you control, choose "left" or "right." That creature can't be blocked this combat except by creatures with flying and creatures in a pile with the chosen label.
pub fn card() -> CardDefinition {
    let divided = || {
        ObjectFilter::creature()
            .opponent_controls()
            .without_keyword(Keyword::Flying)
    };
    CardDefinition::enchantment(RAGING_RIVER, "Raging River", "{R}{R}").with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked).object(creatures_you_control()),
            ),
            vec![],
            Effect::seq(vec![
                // Rule 700.3: the first pile is "left".
                Effect::ChosenBy {
                    chooser: PlayerRef::EachOpponent,
                    effect: Box::new(
                        Effect::separate_piles(
                            CardSource::Matching(divided()),
                            PlayerRef::Controller,
                            CardDestination::Stay,
                            CardDestination::Stay,
                        )
                        .pile_chosen_later(),
                    ),
                }
                .named("left"),
                Effect::Call {
                    name: "right".into(),
                    what: Objects::Matching(
                        divided().with(!Predicate::Is(Objects::named("left"))),
                    ),
                },
                Effect::ForEachObject {
                    what: Objects::Matching(creatures_you_control().attacking()),
                    effect: Box::new(Effect::seq(vec![
                        Effect::ChoosePile {
                            piles: [Objects::named("left"), Objects::named("right")],
                            chooser: PlayerRef::Controller,
                            chosen: CardDestination::Stay,
                            other: CardDestination::Stay,
                            add_to_chosen: false,
                        }
                        .named("chosen"),
                        // Rule 611.2c: a creature in neither pile, or that
                        // wasn't there, can't block it without flying.
                        Effect::UntilEndOfCombat(Box::new(Effect::restrict(
                            Objects::Affected,
                            Restriction::CantBeBlockedBy(
                                ObjectFilter::creature()
                                    .without_keyword(Keyword::Flying)
                                    .with(!Predicate::Is(Objects::named("chosen"))),
                            ),
                        ))),
                    ])),
                },
            ]),
        )
        .with_text("Whenever one or more creatures you control attack, each defending player divides all creatures without flying they control into a \"left\" pile and a \"right\" pile. Then, for each attacking creature you control, choose \"left\" or \"right.\" That creature can't be blocked this combat except by creatures with flying and creatures in a pile with the chosen label."),
    )
}
