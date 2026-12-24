use crate::helpers::*;
use crate::ids::DEATHFORGE_SHAMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deathforge Shaman: Multikicker {R} (You may pay an additional {R} any number of times as you cast this spell.)
// When this creature enters, it deals damage to target player or planeswalker equal to twice the number of times it was kicked.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEATHFORGE_SHAMAN,
        "Deathforge Shaman",
        "{4}{R}",
        &["Ogre", "Shaman"],
        4,
        3,
    )
    .with_ability(Ability::multikicker("{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player_or_planeswalker()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Scaled(Box::new(times_kicked()), 2),
            },
        )
        .with_text("When this creature enters, it deals damage to target player or planeswalker equal to twice the number of times it was kicked."),
    )
}
