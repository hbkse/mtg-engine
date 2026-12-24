use crate::helpers::*;
use crate::ids::OUTPACE_OBLIVION;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Outpace Oblivion: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// When this enchantment enters, it deals 5 damage to up to one target creature or planeswalker.
// {2}, Sacrifice this enchantment: It deals 2 damage to each player who doesn't have max speed.
pub fn card() -> CardDefinition {
    // Rule 120.4d: one damage instruction to every player without max speed
    // (two players: the four cases of who has max speed).
    let hurt = |to: PlayerRef| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Players(to),
        amount: Amount::Fixed(2),
    };
    let opponent_max = Condition::AmountAtLeast {
        amount: Amount::Speed(PlayerRef::EachOpponent),
        n: 4,
    };
    CardDefinition::enchantment(OUTPACE_OBLIVION, "Outpace Oblivion", "{2}{R}")
        .with_ability(Ability::start_your_engines())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature().with_type(CardType::Planeswalker),
                )
                .optional()],
                Effect::damage(5, 0),
            )
            .with_text("When this enchantment enters, it deals 5 damage to up to one target creature or planeswalker."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::if_else(
                    Condition::max_speed(),
                    Effect::when(
                        Condition::Not(Box::new(opponent_max.clone())),
                        hurt(PlayerRef::EachOpponent),
                    ),
                    Effect::if_else(
                        opponent_max,
                        hurt(PlayerRef::Controller),
                        hurt(PlayerRef::EachPlayer),
                    ),
                ),
            )
            .with_text("{2}, Sacrifice this enchantment: It deals 2 damage to each player who doesn't have max speed."),
        )
}
