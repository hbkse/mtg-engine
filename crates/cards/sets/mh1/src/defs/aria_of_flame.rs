use crate::helpers::*;
use crate::ids::ARIA_OF_FLAME;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Aria of Flame: When this enchantment enters, each opponent gains 10 life.
// Whenever you cast an instant or sorcery spell, put a verse counter on this enchantment, then it deals damage equal to the number of verse counters on it to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ARIA_OF_FLAME, "Aria of Flame", "{2}{R}")
        .with_ability(
            Ability::when_enters(Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::GainLife {
                    player: PlayerRef::ThatPlayer,
                    amount: Amount::Fixed(10),
                }),
            })
            .with_text("When this enchantment enters, each opponent gains 10 life."),
        )
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::seq(vec![
                    put_counters(Objects::This, named("verse"), 1),
                    // Rule 608.2h: as it last existed, if it has left.
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: counters_on_this(named("verse")),
                    },
                ]),
            )
            .with_text("Whenever you cast an instant or sorcery spell, put a verse counter on this enchantment, then it deals damage equal to the number of verse counters on it to target player or planeswalker."),
        )
}
