use crate::ids::LUST_FOR_WAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lust for War: Enchant creature
// Whenever enchanted creature becomes tapped, this Aura deals 3 damage to that creature's controller.
// Enchanted creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::aura(LUST_FOR_WAR, "Lust for War", "{2}{R}", ObjectFilter::creature())
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached()),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                    amount: Amount::Fixed(3),
                },
            )
            .with_text("Whenever enchanted creature becomes tapped, this Aura deals 3 damage to that creature's controller."),
        )
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
}
