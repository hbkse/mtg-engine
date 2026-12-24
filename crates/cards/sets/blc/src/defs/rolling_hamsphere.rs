use crate::helpers::*;
use crate::ids::ROLLING_HAMSPHERE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rolling Hamsphere: This Vehicle gets +1/+1 for each Hamster you control.
// Whenever this Vehicle attacks, create three 1/1 red Hamster creature tokens, then it deals X damage to any target, where X is the number of Hamsters you control.
// Crew 3
pub fn card() -> CardDefinition {
    let hamsters = || count(ObjectFilter::permanent().subtype("Hamster").you_control());
    CardDefinition::artifact(ROLLING_HAMSPHERE, "Rolling Hamsphere", "{7}")
        .with_subtypes(&["Vehicle"])
        .with_pt(4, 4)
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: hamsters(),
            toughness: hamsters(),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::create_tokens(token("blc", token_ids::HAMSTER), 3),
                    // X counts the new Hamsters.
                    Effect::DealDamage {
                        from: Objects::This,
                        to: 0.into(),
                        amount: hamsters(),
                    },
                ]),
            )
            .with_text("Whenever this Vehicle attacks, create three 1/1 red Hamster creature tokens, then it deals X damage to any target, where X is the number of Hamsters you control."),
        )
        .with_ability(Ability::crew(3))
}
