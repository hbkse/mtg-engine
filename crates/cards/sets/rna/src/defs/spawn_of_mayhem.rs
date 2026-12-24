use crate::ids::SPAWN_OF_MAYHEM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};

// Spawn of Mayhem: Spectacle {1}{B}{B} (You may cast this spell for its spectacle cost rather than its mana cost if an opponent lost life this turn.)
// Flying, trample
// At the beginning of your upkeep, this creature deals 1 damage to each player. Then if you have 10 or less life, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPAWN_OF_MAYHEM, "Spawn of Mayhem", "{2}{B}{B}", &["Demon"], 4, 4)
        .with_ability(Ability::spectacle("{1}{B}{B}"))
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::EachPlayer),
                        amount: Amount::Fixed(1),
                    },
                    // Ten or less life: not eleven or more.
                    Effect::when(
                        Condition::Not(Box::new(Condition::AmountAtLeast {
                            amount: Amount::LifeOf(PlayerRef::Controller),
                            n: 11,
                        })),
                        Effect::plus_one_counters_on_self(1),
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, this creature deals 1 damage to each player. Then if you have 10 or less life, put a +1/+1 counter on this creature."),
        )
}
