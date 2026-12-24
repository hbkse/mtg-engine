use crate::helpers::*;
use crate::ids::PUMPKIN_BOMBS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pumpkin Bombs: {T}, Discard two cards: Draw three cards, then put a fuse counter on this artifact. It deals damage equal to the number of fuse counters on it to target opponent. They gain control of this artifact.
pub fn card() -> CardDefinition {
    let fuse = || named("fuse");
    CardDefinition::artifact(PUMPKIN_BOMBS, "Pumpkin Bombs", "{1}{R}").with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::DiscardCards {
                    filter: ObjectFilter::card_in_hand(),
                    count: 2,
                    together: vec![],
                },
            ],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(3),
                put_counters(Objects::This, fuse(), 1),
                // Rule 608.2h: as it last existed, if it has left.
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(fuse()),
                    },
                },
                Effect::GainControl {
                    what: Objects::This,
                    player: PlayerRef::Target(0),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("{T}, Discard two cards: Draw three cards, then put a fuse counter on this artifact. It deals damage equal to the number of fuse counters on it to target opponent. They gain control of this artifact."),
    )
}
