use crate::helpers::*;
use crate::ids::HELIOPHIAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Heliophial: Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast it.)
// {2}, Sacrifice this artifact: It deals damage equal to the number of charge counters on it to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HELIOPHIAL, "Heliophial", "{5}")
.sunburst()
.with_ability(Ability::activated(vec![mana("{2}"), Cost::SacrificeThis], vec![TargetSpec::any_target()], Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: charge_counters(),
                }).with_text("{2}, Sacrifice this artifact: It deals damage equal to the number of charge counters on it to any target."))
}
