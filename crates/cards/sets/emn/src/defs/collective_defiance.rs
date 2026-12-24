use crate::ids::COLLECTIVE_DEFIANCE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Collective Defiance: Escalate {1} (Pay this cost for each mode chosen beyond the first.)
// Choose one or more —
// • Target player discards all the cards in their hand, then draws that many cards.
// • Collective Defiance deals 4 damage to target creature.
// • Collective Defiance deals 3 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COLLECTIVE_DEFIANCE, "Collective Defiance", "{1}{R}{R}")
        .modal_choose(
            3,
            false,
            vec![
                (
                    vec![TargetSpec::player()],
                    Effect::seq(vec![
                        Effect::Discard {
                            player: PlayerRef::Target(0),
                            count: None,
                        }
                        .named("discarded"),
                        Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::named("discarded"),
                        },
                    ]),
                ),
                (vec![TargetSpec::creature()], Effect::damage(4, 0)),
                (
                    vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                        TargetFilter::Player(ControllerFilter::Opponent),
                        TargetFilter::Object(
                            ObjectFilter::permanent().with_type(CardType::Planeswalker),
                        ),
                    ]))],
                    Effect::damage(3, 0),
                ),
            ],
        )
        .choosing_at_least(1)
        .escalate("{1}")
}
