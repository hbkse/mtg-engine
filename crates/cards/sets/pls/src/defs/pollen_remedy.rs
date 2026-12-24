use crate::ids::POLLEN_REMEDY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageShield, DamageTo};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pollen Remedy: Kicker—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast this spell.)
// Prevent the next 3 damage that would be dealt this turn to any number of targets, divided as you choose. If this spell was kicked, prevent the next 6 damage this way instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(POLLEN_REMEDY, "Pollen Remedy", "{W}")
        .with_ability(Ability::kicker_with(vec![Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )]))
        .spell(
            // Rules 601.2b / 601.2d: kicked is known as the damage is divided.
            vec![TargetSpec::any_target().divided_amount(Amount::IfElse {
                condition: Box::new(Condition::Kicked),
                then: Box::new(Amount::Fixed(6)),
                otherwise: Box::new(Amount::Fixed(3)),
            })],
            DamageShield::to(DamageTo::EachTarget)
                .next(Amount::Listings)
                .effect(),
        )
}
