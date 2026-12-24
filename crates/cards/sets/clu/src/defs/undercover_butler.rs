use crate::ids::UNDERCOVER_BUTLER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Undercover Butler: Whenever this creature attacks the player with the most life or tied for most life, it can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNDERCOVER_BUTLER, "Undercover Butler", "{2}{U/B}", &["Human", "Rogue"], 2, 3)
        .with_ability(
            // Rule 603.2: attacking a player (508.1b), not a planeswalker,
            // whose life total no other player's exceeds.
            Ability::triggered(
                Trigger::While {
                    trigger: Box::new(Trigger::this_attacks()),
                    condition: Condition::All(vec![
                        Condition::Matches {
                            what: Objects::This,
                            filter: ObjectFilter::creature().attacking_player(ControllerFilter::Any),
                        },
                        Condition::AmountAtLeast {
                            amount: Amount::Minus(
                                Box::new(Amount::LifeOf(PlayerRef::DefendingPlayer)),
                                Box::new(Amount::GreatestForPlayers {
                                    players: PlayerRef::EachPlayer,
                                    amount: Box::new(Amount::LifeOf(PlayerRef::ThatPlayer)),
                                }),
                            ),
                            n: 0,
                        },
                    ]),
                },
                vec![],
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            )
            .with_text("Whenever this creature attacks the player with the most life or tied for most life, it can't be blocked this turn."),
        )
}
