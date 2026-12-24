use crate::ids::SPIDER_MAN_2099;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Spider-Man 2099: From the Future — You can't cast Spider-Man 2099 during your first, second, or third turns of the game.
// Double strike, vigilance
// At the beginning of your end step, if you've played a land or cast a spell this turn from anywhere other than your hand, Spider-Man 2099 deals damage equal to his power to any target.
pub fn card() -> CardDefinition {
    // Rule 305.1: the zone a land was played from, as the event recorded
    // it. Other than the hand, a land can be played here only from a
    // graveyard, exile or a library (no command zone).
    let land_from = |zone: FilterZone| Condition::Happened {
        event: EventFilter::new(EventKind::LandPlayed)
            .by(Who::You)
            .from(zone),
        window: Window::ThisTurn,
    };
    // Rule 601.2a: a spell as it was cast, from where it was cast.
    let spell_not_from_hand = Condition::Happened {
        event: EventFilter::new(EventKind::SpellCast)
            .by(Who::You)
            .object(ObjectFilter::spell().not_cast_from_hand()),
        window: Window::ThisTurn,
    };
    let lands = [
        FilterZone::Graveyard,
        FilterZone::Exile,
        FilterZone::Library,
    ];
    CardDefinition::creature(
        SPIDER_MAN_2099,
        "Spider-Man 2099",
        "{U}{R}",
        &["Spider", "Human", "Hero"],
        2,
        3,
    )
    .legendary()
    // Rule 500.1: the turns this player has taken, the current one included.
    .with_ability(Ability::CastOnly(Condition::Any(vec![
        Condition::Not(Box::new(Condition::YourTurn)),
        Condition::AmountAtLeast {
            amount: Amount::TurnsTaken(PlayerRef::Controller),
            n: 4,
        },
    ])))
    .with_keywords(&[Keyword::DoubleStrike, Keyword::Vigilance])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Any(
                lands
                    .into_iter()
                    .map(land_from)
                    .chain([spell_not_from_hand])
                    .collect(),
            ),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("At the beginning of your end step, if you've played a land or cast a spell this turn from anywhere other than your hand, Spider-Man 2099 deals damage equal to his power to any target."),
    )
}
