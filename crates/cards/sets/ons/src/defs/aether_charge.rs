use crate::helpers::*;
use crate::ids::AETHER_CHARGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aether Charge: Whenever a Beast you control enters, you may have it deal 4 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AETHER_CHARGE, "Aether Charge", "{4}{R}").with_ability(
        Ability::triggered(
            Trigger::enters(of_type("Beast").you_control()),
            vec![opponent_or_planeswalker()],
            may(Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(4),
            }),
        )
        .with_text("Whenever a Beast you control enters, you may have it deal 4 damage to target opponent or planeswalker."),
    )
}
