use crate::helpers::*;
use crate::ids::SPARK_HARVEST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spark Harvest: As an additional cost to cast this spell, sacrifice a creature or pay {3}{B}.
// Destroy target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPARK_HARVEST, "Spark Harvest", "{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeOrPay {
            filter: creatures_you_control(),
            mana: cost("{3}{B}"),
        }))
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::Destroy(Objects::Target(0)),
        )
}
