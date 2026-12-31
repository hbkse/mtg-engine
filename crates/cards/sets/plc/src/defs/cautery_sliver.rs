use crate::helpers::*;
use crate::ids::CAUTERY_SLIVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetFilter, TargetSpec};

// Cautery Sliver: All Slivers have "{1}, Sacrifice this permanent: This permanent deals 1 damage to any target."
// All Slivers have "{1}, Sacrifice this permanent: Prevent the next 1 damage that would be dealt to target player, planeswalker, or Sliver creature this turn."
pub fn card() -> CardDefinition {
    let sliver = || ObjectFilter::permanent().subtype("Sliver");
    CardDefinition::creature(
        CAUTERY_SLIVER,
        "Cautery Sliver",
        "{R}{W}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: sliver(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{1}, Sacrifice this permanent: This permanent deals 1 damage to any target."),
        ),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: sliver(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                    TargetFilter::PlayerOrPlaneswalker,
                    TargetFilter::Object(ObjectFilter::permanent().subtype("Sliver")),
                ]))],
                DamageShield::to(DamageTo::Target(0))
                    .next(Amount::Fixed(1))
                    .effect(),
            )
            .with_text("{1}, Sacrifice this permanent: Prevent the next 1 damage that would be dealt to target player, planeswalker, or Sliver creature this turn."),
        ),
    }))
}
