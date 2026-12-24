use crate::helpers::*;
use crate::ids::EMBER_FIST_ZUBERA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Ember-Fist Zubera: When this creature dies, it deals damage to any target equal to the number of Zubera that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(EMBER_FIST_ZUBERA, "Ember-Fist Zubera", "{1}{R}", &["Zubera", "Spirit"], 1, 2)
.with_ability(Ability::triggered(Trigger::this_dies(), vec![TargetSpec::any_target()], Effect::DealDamage { from: Objects::This, to: DamageTo::Target(0), amount: zubera_died() }).with_text("When this creature dies, it deals damage to any target equal to the number of Zubera that died this turn."))
}
