use crate::ids::SHAH_OF_NAAR_ISLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Shah of Naar Isle: Trample
// Echo {0} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature's echo cost is paid, each opponent may draw up to three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHAH_OF_NAAR_ISLE,
        "Shah of Naar Isle",
        "{3}{R}",
        &["Efreet"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::echo("{0}"))
    // Rule 702.30a: a separate triggered ability, after the echo trigger.
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::EchoPaid).object(ObjectFilter::attached_self()),
            ),
            vec![],
            // Rule 101.4: each opponent chooses how many, up to three.
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::ChosenBy {
                    chooser: PlayerRef::ThatPlayer,
                    effect: Box::new(Effect::ChoiceOf(
                        (0..=3)
                            .map(|n| Effect::DrawCards {
                                player: PlayerRef::ThatPlayer,
                                count: Amount::Fixed(n),
                            })
                            .collect(),
                    )),
                }),
            },
        )
        .with_text(
            "When this creature's echo cost is paid, each opponent may draw up to three cards.",
        ),
    )
}
