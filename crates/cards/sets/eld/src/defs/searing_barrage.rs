use crate::helpers::*;
use crate::ids::SEARING_BARRAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Searing Barrage: Searing Barrage deals 5 damage to target creature.
// Adamant — If at least three red mana was spent to cast this spell, Searing Barrage deals 3 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SEARING_BARRAGE, "Searing Barrage", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(5, 0),
            Effect::when(
                adamant(ManaType::Red),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Fixed(3),
                },
            ),
        ]),
    )
}
