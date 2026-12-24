use crate::ids::STEAL_THE_SHOW;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Steal the Show: Choose one or both —
// • Target player discards any number of cards, then draws that many cards.
// • Steal the Show deals damage equal to the number of instant and sorcery cards in your graveyard to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STEAL_THE_SHOW, "Steal the Show", "{2}{R}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::player()],
                    Effect::seq(vec![
                        Effect::DiscardAnyNumber {
                            player: PlayerRef::Target(0),
                            max: None,
                        }
                        .named("discarded"),
                        Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::named("discarded"),
                        },
                    ]),
                ),
                (
                    vec![TargetSpec::creature_or_planeswalker()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Aggregate {
                            over: Objects::Matching(
                                ObjectFilter::card_in_graveyard()
                                    .any_type(&[Instant, Sorcery])
                                    .you_control(),
                            ),
                            what: Aggregate::Count,
                        },
                    },
                ),
            ],
        )
        .choosing_at_least(1)
}
