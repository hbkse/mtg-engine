use crate::ids::OB_NIXILIS_THE_HATE_TWISTED;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ob Nixilis, the Hate-Twisted: Whenever an opponent draws a card, Ob Nixilis deals 1 damage to that player.
// −2: Destroy target creature. Its controller draws two cards.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        OB_NIXILIS_THE_HATE_TWISTED,
        "Ob Nixilis, the Hate-Twisted",
        "{3}{B}{B}",
        "Nixilis",
        5,
    )
    .legendary()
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
        .with_text("Whenever an opponent draws a card, Ob Nixilis deals 1 damage to that player."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::DrawCards {
                    player: PlayerRef::ControllerOfTarget(0),
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("−2: Destroy target creature. Its controller draws two cards."),
    )
}
