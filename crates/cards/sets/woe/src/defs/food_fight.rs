use crate::helpers::*;
use crate::ids::FOOD_FIGHT;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Food Fight: Artifacts you control have "{2}, Sacrifice this artifact: It deals damage to any target equal to 1 plus the number of permanents named Food Fight you control."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FOOD_FIGHT, "Food Fight", "{1}{R}").with_ability(Ability::Static(
        StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
            ability: Box::new(
                Ability::activated(
                    vec![mana("{2}"), Cost::SacrificeThis],
                    vec![TargetSpec::any_target()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Plus(
                            Box::new(count(
                                ObjectFilter::permanent().named("Food Fight").you_control(),
                            )),
                            1,
                        ),
                    },
                )
                .with_text("{2}, Sacrifice this artifact: It deals damage to any target equal to 1 plus the number of permanents named Food Fight you control."),
            ),
        },
    ))
}
