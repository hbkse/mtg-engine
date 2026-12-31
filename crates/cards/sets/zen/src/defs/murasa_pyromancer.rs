use crate::helpers::*;
use crate::ids::MURASA_PYROMANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Murasa Pyromancer: Whenever this creature or another Ally you control enters, you may have this creature deal damage to target creature equal to the number of Allies you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MURASA_PYROMANCER, "Murasa Pyromancer", "{4}{R}{R}", &["Human", "Shaman", "Ally"], 3, 2).with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(ObjectFilter::permanent().you_control().subtype("Ally")),
                }),
            },
        )
        .with_text("Whenever this creature or another Ally you control enters, you may have this creature deal damage to target creature equal to the number of Allies you control."),
    )
}
