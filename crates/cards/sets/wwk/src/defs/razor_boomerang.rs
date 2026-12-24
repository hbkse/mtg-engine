use crate::ids::RAZOR_BOOMERANG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Razor Boomerang: Equipped creature has "{T}, Unattach Razor Boomerang: It deals 1 damage to any target. Return Razor Boomerang to its owner's hand."
// Equip {2}
pub fn card() -> CardDefinition {
    let boomerang = || ObjectFilter::permanent().with(Predicate::Source(SourceRelation::Granter));
    CardDefinition::equipment(RAZOR_BOOMERANG, "Razor Boomerang", "{3}", "{2}").with_ability(Ability::Static(
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Tap, Cost::Unattach(boomerang())],
                    vec![TargetSpec::any_target()],
                    Effect::seq(vec![
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Fixed(1),
                        },
                        Effect::ReturnToHand(Objects::Matching(boomerang())),
                    ]),
                )
                .with_text("{T}, Unattach Razor Boomerang: It deals 1 damage to any target. Return Razor Boomerang to its owner's hand."),
            ),
        },
    ))
}
