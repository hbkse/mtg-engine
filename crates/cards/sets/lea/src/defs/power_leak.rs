use crate::helpers::*;
use crate::ids::POWER_LEAK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Power Leak: Enchant enchantment
// At the beginning of the upkeep of enchanted enchantment's controller, that player may pay any amount of mana. This Aura deals 2 damage to that player. Prevent X of that damage, where X is the amount of mana that player paid this way.
pub fn card() -> CardDefinition {
    let that_player = || DamageTo::Players(PlayerRef::Triggering);
    CardDefinition::aura(
        POWER_LEAK,
        "Power Leak",
        "{1}{U}",
        ObjectFilter::permanent().with_type(CardType::Enchantment),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached),
            vec![],
            Effect::seq(vec![
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::ManaAnyNumberOfTimes(cost("{1}")),
                    // Rule 615.7: X of the damage this is about to deal.
                    then: Some(Box::new(
                        DamageShield::to(that_player())
                            .from(Objects::This)
                            .next_time()
                            .next(Amount::X)
                            .effect(),
                    )),
                    otherwise: None,
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: that_player(),
                    amount: Amount::Fixed(2),
                },
            ]),
        )
        .with_text("At the beginning of the upkeep of enchanted enchantment's controller, that player may pay any amount of mana. This Aura deals 2 damage to that player. Prevent X of that damage, where X is the amount of mana that player paid this way."),
    )
}
