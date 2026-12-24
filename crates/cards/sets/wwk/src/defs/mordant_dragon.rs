use crate::helpers::*;
use crate::ids::MORDANT_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mordant Dragon: Flying
// {1}{R}: This creature gets +1/+0 until end of turn.
// Whenever this creature deals combat damage to a player, you may have it deal that much damage to target creature that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MORDANT_DRAGON,
        "Mordant Dragon",
        "{3}{R}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                ObjectFilter::creature().controlled_by(ControllerFilter::TriggeringPlayer),
            )],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                }),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may have it deal that much damage to target creature that player controls."),
    )
}
