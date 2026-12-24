use crate::helpers::discarded_by_that_player;
use crate::ids::INCENDIARY_COMMAND;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Incendiary Command: Choose two —
// • Incendiary Command deals 4 damage to target player or planeswalker.
// • Incendiary Command deals 2 damage to each creature.
// • Destroy target nonbasic land.
// • Each player discards all the cards in their hand, then draws that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INCENDIARY_COMMAND, "Incendiary Command", "{3}{R}{R}").modal_choose(
        2,
        false,
        vec![
            (
                vec![TargetSpec::player_or_planeswalker()],
                Effect::damage(4, 0),
            ),
            (
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Fixed(2),
                },
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .not_supertype(Supertype::Basic),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![],
                Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::EachPlayer,
                        count: None,
                    },
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::DrawCards {
                            player: PlayerRef::ThatPlayer,
                            count: discarded_by_that_player(),
                        }),
                    },
                ]),
            ),
        ],
    )
}
