use crate::helpers::*;
use crate::ids::AGGRESSIVE_SABOTAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Aggressive Sabotage: Kicker {R} (You may pay an additional {R} as you cast this spell.)
// Target player discards two cards. If this spell was kicked, it deals 3 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AGGRESSIVE_SABOTAGE, "Aggressive Sabotage", "{2}{B}")
        .with_ability(Ability::kicker("{R}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                discard_for(2, PlayerRef::Target(0)),
                Effect::when(
                    Condition::Kicked,
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Target(0)),
                        amount: Amount::Fixed(3),
                    },
                ),
            ]),
        )
}
