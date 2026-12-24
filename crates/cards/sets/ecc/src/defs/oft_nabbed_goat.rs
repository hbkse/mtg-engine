use crate::helpers::*;
use crate::ids::OFT_NABBED_GOAT;
use mtg_engine_core::ability::{Ability, Activator, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Oft-Nabbed Goat: {1}: Draw a card. Gain control of this creature and put a -1/-1 counter on it. Only your opponents may activate this ability and only as a sorcery.
// When this creature dies, if it had one or more -1/-1 counters on it, its owner draws that many cards and each other player loses that much life.
pub fn card() -> CardDefinition {
    // Rules 603.10a / 608.2h: as it last existed.
    let counters = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(CounterKind::MinusOneMinusOne),
    };
    CardDefinition::creature(OFT_NABBED_GOAT, "Oft-Nabbed Goat", "{1}{B}", &["Goat"], 0, 5)
        .with_ability(
            // Rules 602.1b / 602.5d: "you" is the opponent who activated it.
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::GainControl {
                        what: Objects::This,
                        player: PlayerRef::Controller,
                        until_end_of_turn: false,
                    },
                    Effect::PutCounters {
                        on: Objects::This,
                        counter: CounterKind::MinusOneMinusOne,
                        count: Amount::Fixed(1),
                    },
                ]),
            )
            .activated_by(Activator::Opponents)
            .activate_only_as_sorcery()
            .with_text("{1}: Draw a card. Gain control of this creature and put a -1/-1 counter on it. Only your opponents may activate this ability and only as a sorcery."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::this_dies(),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self()
                        .with_counter(CounterKind::MinusOneMinusOne),
                },
                vec![],
                // "Each other player" than its owner.
                Effect::ForEachPlayer {
                    players: PlayerRef::OwnerOfThis,
                    effect: Box::new(Effect::seq(vec![
                        Effect::DrawCards {
                            player: PlayerRef::ThatPlayer,
                            count: counters(),
                        },
                        Effect::LoseLife {
                            player: PlayerRef::EachOtherThanThatPlayer,
                            amount: counters(),
                        },
                    ])),
                },
            )
            .with_text("When this creature dies, if it had one or more -1/-1 counters on it, its owner draws that many cards and each other player loses that much life."),
        )
}
