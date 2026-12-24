use crate::ids::NEKUSAR_THE_MINDRAZER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Nekusar, the Mindrazer: At the beginning of each player's draw step, that player draws an additional card.
// Whenever an opponent draws a card, Nekusar deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEKUSAR_THE_MINDRAZER,
        "Nekusar, the Mindrazer",
        "{2}{U}{B}{R}",
        &["Zombie", "Wizard"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Draw, Who::Any),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "At the beginning of each player's draw step, that player draws an additional card.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Opponent, None),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Triggering),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever an opponent draws a card, Nekusar deals 1 damage to that player."),
    )
}
