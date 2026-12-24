use crate::helpers::*;
use crate::ids::HANKYU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Hankyu: Equipped creature has "{T}: Put an aim counter on Hankyu" and "{T}, Remove all aim counters from Hankyu: This creature deals damage to any target equal to the number of aim counters removed this way."
// Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    let hankyu = || ObjectFilter::permanent().granting_source();
    let aim = || named("aim");
    CardDefinition::artifact(HANKYU, "Hankyu", "{1}")
.with_subtypes(&["Equipment"])
.with_ability(Ability::equip("{4}"))
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: ObjectFilter::attached(), ability: Box::new(
    Ability::activated(vec![Cost::Tap], vec![], put_counters(Objects::Matching(hankyu()), aim(), 1)).with_text("{T}: Put an aim counter on Hankyu.")) }))
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: ObjectFilter::attached(), ability: Box::new(
    Ability::activated(vec![Cost::Tap, Cost::remove_counters_from(hankyu(), aim(), Amount::Quantity { of: Objects::Matching(hankyu()), what: Quantity::Counters(aim()) })], vec![TargetSpec::any_target()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: Amount::X })
    .with_x_is(Amount::Quantity { of: Objects::Matching(hankyu()), what: Quantity::Counters(aim()) })
    .with_text("{T}, Remove all aim counters from Hankyu: This creature deals damage to any target equal to the number of aim counters removed this way.")) }))
}
