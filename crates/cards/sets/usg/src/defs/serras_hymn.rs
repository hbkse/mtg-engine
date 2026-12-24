use crate::helpers::*;
use crate::ids::SERRAS_HYMN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::TargetSpec;

// Serra's Hymn: At the beginning of your upkeep, you may put a verse counter on this enchantment.
// Sacrifice this enchantment: Prevent the next X damage that would be dealt this turn to any number of targets, divided as you choose, where X is the number of verse counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SERRAS_HYMN, "Serra's Hymn", "{W}")
.with_ability(may_add_counter_each_upkeep("verse", "At the beginning of your upkeep, you may put a verse counter on this enchantment."))
// Rules 601.2d / 615.7: a shield for each target with its share.
.with_ability(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::any_target().divided_amount(counters_on_this(named("verse")))], DamageShield::to(DamageTo::EachTarget).next(Amount::Listings).effect()).with_text("Sacrifice this enchantment: Prevent the next X damage that would be dealt this turn to any number of targets, divided as you choose, where X is the number of verse counters on this enchantment."))
}
