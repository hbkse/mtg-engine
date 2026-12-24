use crate::helpers::*;
use crate::ids::PARAPET_THRASHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Parapet Thrasher: Flying
// Whenever one or more Dragons you control deal combat damage to an opponent, choose one that hasn't been chosen this turn —
// • Destroy target artifact that opponent controls.
// • This creature deals 4 damage to each other opponent.
// • Exile the top card of your library. You may play it this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PARAPET_THRASHER, "Parapet Thrasher", "{2}{R}{R}", &["Dragon"], 4, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_modal(
                Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Opponent, Some(true)).source(
                        ObjectFilter::permanent().subtype("Dragon").you_control(),
                    ),
                ),
                None,
                vec![
                    (
                        vec![TargetSpec::object(
                            ObjectFilter::permanent()
                                .with_type(CardType::Artifact)
                                .triggering_player_controls(),
                        )],
                        Effect::Destroy(Objects::Target(0)),
                    ),
                    (
                        vec![],
                        // "Each other opponent" than the one dealt the damage.
                        Effect::ForEachPlayer {
                            players: PlayerRef::EachOpponent,
                            effect: Box::new(Effect::when(
                                Condition::Not(Box::new(Condition::SamePlayer(
                                    PlayerRef::ThatPlayer,
                                    PlayerRef::Triggering,
                                ))),
                                Effect::DealDamage {
                                    from: Objects::This,
                                    to: DamageTo::Players(PlayerRef::ThatPlayer),
                                    amount: Amount::Fixed(4),
                                },
                            )),
                        },
                    ),
                    (vec![], may_play_top(1, None, PlayUntil::EndOfTurn)),
                ],
                false,
            )
            .modes_once_each_turn()
            .with_text("Whenever one or more Dragons you control deal combat damage to an opponent, choose one that hasn't been chosen this turn —"),
        )
}
