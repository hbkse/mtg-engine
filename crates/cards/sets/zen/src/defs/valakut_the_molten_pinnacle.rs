use crate::helpers::*;
use crate::ids::VALAKUT_THE_MOLTEN_PINNACLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Valakut, the Molten Pinnacle: This land enters tapped.
// Whenever a Mountain you control enters, if you control at least five other Mountains, you may have this land deal 3 damage to any target.
// {T}: Add {R}.
pub fn card() -> CardDefinition {
    CardDefinition::land(VALAKUT_THE_MOLTEN_PINNACLE, "Valakut, the Molten Pinnacle")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered_if(
                Trigger::enters(ObjectFilter::permanent().subtype("Mountain").you_control()),
                Condition::AmountAtLeast {
                    amount: count(
                        ObjectFilter::permanent()
                            .subtype("Mountain")
                            .you_control()
                            .with(Predicate::Not(Box::new(Predicate::Is(Objects::Triggering)))),
                    ),
                    n: 5,
                },
                vec![TargetSpec::any_target()],
                Effect::Optional {
                    effect: Box::new(Effect::damage(3, 0)),
                },
            )
            .with_text("Whenever a Mountain you control enters, if you control at least five other Mountains, you may have this land deal 3 damage to any target."),
        )
        .with_ability(Ability::tap_for_mana(ManaType::Red))
}
