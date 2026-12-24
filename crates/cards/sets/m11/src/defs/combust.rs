use crate::ids::COMBUST;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Combust: This spell can't be countered.
// Combust deals 5 damage to target white or blue creature. The damage can't be prevented.
pub fn card() -> CardDefinition {
    CardDefinition::instant(COMBUST, "Combust", "{1}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .color(Color::White)
                    .color(Color::Blue),
            )],
            Effect::seq(vec![
                // Rule 615.12.
                Effect::damage_by_cant_be_prevented(Objects::This),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(5),
                },
            ]),
        )
}
