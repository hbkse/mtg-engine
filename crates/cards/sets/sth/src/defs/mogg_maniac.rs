use crate::helpers::*;
use crate::ids::MOGG_MANIAC;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mogg Maniac: Whenever this creature is dealt damage, it deals that much damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOGG_MANIAC, "Mogg Maniac", "{1}{R}", &["Goblin"], 1, 1).with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![opponent_or_planeswalker()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, it deals that much damage to target opponent or planeswalker."),
    )
}
