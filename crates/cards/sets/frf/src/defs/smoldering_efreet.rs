use crate::ids::SMOLDERING_EFREET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Smoldering Efreet: When this creature dies, it deals 2 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SMOLDERING_EFREET,
        "Smoldering Efreet",
        "{1}{R}",
        &["Efreet", "Monk"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::Controller),
                amount: Amount::Fixed(2),
            },
        )
        .with_text("When this creature dies, it deals 2 damage to you."),
    )
}
