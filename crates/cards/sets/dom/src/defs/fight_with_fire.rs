use crate::ids::FIGHT_WITH_FIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fight with Fire: Kicker {5}{R} (You may pay an additional {5}{R} as you cast this spell.)
// Fight with Fire deals 5 damage to target creature. If this spell was kicked, it deals 10 damage divided as you choose among any number of targets instead. (Those targets can include players and planeswalkers.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FIGHT_WITH_FIRE, "Fight with Fire", "{2}{R}")
        .with_ability(Ability::kicker("{5}{R}"))
        .spell(
            // Rule 702.33g: kicked, only the divided targets; unkicked, only the creature.
            vec![
                TargetSpec::creature().unless_kicked(),
                TargetSpec::any_target().divided(10).if_kicked(),
            ],
            Effect::if_else(
                Condition::Kicked,
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Fixed(5),
                },
            ),
        )
}
