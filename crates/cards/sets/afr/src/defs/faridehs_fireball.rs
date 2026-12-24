use crate::ids::FARIDEHS_FIREBALL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Farideh's Fireball: Farideh's Fireball deals 5 damage to target creature or planeswalker. Roll a d20.
// 1—9 | Farideh's Fireball deals 2 damage to each player.
// 10—20 | Farideh's Fireball deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    let two_to = |players: PlayerRef| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Players(players),
        amount: Amount::Fixed(2),
    };
    CardDefinition::instant(FARIDEHS_FIREBALL, "Farideh's Fireball", "{3}{R}{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::damage(5, 0),
            Effect::roll_die(
                20,
                vec![
                    (1, 9, two_to(PlayerRef::EachPlayer)),
                    (10, 20, two_to(PlayerRef::EachOpponent)),
                ],
            ),
        ]),
    )
}
