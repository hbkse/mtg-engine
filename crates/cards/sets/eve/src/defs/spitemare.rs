use crate::ids::SPITEMARE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spitemare: Whenever this creature is dealt damage, it deals that much damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPITEMARE,
        "Spitemare",
        "{2}{R/W}{R/W}",
        &["Elemental"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text(
            "Whenever this creature is dealt damage, it deals that much damage to any target.",
        ),
    )
}
