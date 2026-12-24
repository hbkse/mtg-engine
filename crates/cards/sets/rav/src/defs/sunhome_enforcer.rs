use crate::helpers::*;
use crate::ids::SUNHOME_ENFORCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sunhome Enforcer: Whenever this creature deals combat damage, you gain that much life.
// {1}{R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNHOME_ENFORCER,
        "Sunhome Enforcer",
        "{2}{R}{W}",
        &["Giant", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                Some(true),
                DamageRecipient::Anything,
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature deals combat damage, you gain that much life."),
    )
    .with_ability(
        Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
}
