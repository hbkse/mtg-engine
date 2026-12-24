use crate::helpers::*;
use crate::ids::TORRENT_SCULPTOR_FLAMETHROWER_SONATA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Torrent Sculptor: Ward {2}
// When this creature enters, exile an instant or sorcery card from your graveyard. Put a number of +1/+1 counters on this creature equal to half that card's mana value, rounded up.
// // Flamethrower Sonata: Discard a card, then draw a card. When you discard an instant or sorcery card this way, Flamethrower Sonata deals damage equal to that card's mana value to target creature or planeswalker you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORRENT_SCULPTOR_FLAMETHROWER_SONATA,
        "Torrent Sculptor",
        "{2}{U}{U}",
        &["Merfolk", "Wizard"],
        2,
        2,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                instant_or_sorcery_in_your_graveyard(),
                1,
            ).named("chosen"),
            Effect::exile(Objects::named("chosen")).named("exiled"),
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::Half {
                    of: Box::new(Amount::Aggregate {
                        over: Objects::named("exiled"),
                        what: Aggregate::TotalManaValue,
                    }),
                    round_up: true,
                },
            },
        ]))
        .with_text("When this creature enters, exile an instant or sorcery card from your graveyard. Put a number of +1/+1 counters on this creature equal to half that card's mana value, rounded up."),
    )
    .with_modal_back_face(
        CardDefinition::sorcery(
            TORRENT_SCULPTOR_FLAMETHROWER_SONATA,
            "Flamethrower Sonata",
            "{1}{R}",
        )
        .spell(
            vec![],
            Effect::seq(vec![
                discard(1).named("discarded"),
                // Rule 603.12: "When you discard an instant or sorcery card
                // this way"; the discarded card is "discarded".
                Effect::SetX(Amount::Aggregate {
                    over: Objects::named("discarded"),
                    what: Aggregate::TotalManaValue,
                }),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("discarded"),
                        // Wherever the discarded card went (exile, by
                        // madness, 702.35a).
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .any_type(&[
                                mtg_engine_core::card::CardType::Instant,
                                mtg_engine_core::card::CardType::Sorcery,
                            ]),
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            creature_or_planeswalker().opponent_controls(),
                        )],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::X,
                        }),
                    },
                ),
                Effect::draw(1),
            ]),
        ),
    )
}
