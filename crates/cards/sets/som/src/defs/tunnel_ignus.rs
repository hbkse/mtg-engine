use crate::ids::TUNNEL_IGNUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::target::*;

// Tunnel Ignus: Whenever a land enters under an opponent's control, if that player had another land enter the battlefield under their control this turn, this creature deals 3 damage to that player.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(TUNNEL_IGNUS, "Tunnel Ignus", "{1}{R}", &["Elemental"], 2, 1)
        .with_ability(
            Ability::triggered_if(
                Trigger::enters(land().opponent_controls()),
                // The entering land is among the lands that entered under
                // that player's control this turn: another one did too.
                // Two players: the opponent whose land entered is the only
                // one to ask about.
                Condition::ForAnyPlayer {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: Amount::CountEvents {
                            event: EventFilter::enters(land())
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisTurn,
                        },
                        n: 2,
                    }),
                },
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("Whenever a land enters under an opponent's control, if that player had another land enter the battlefield under their control this turn, this creature deals 3 damage to that player."),
        )
}
