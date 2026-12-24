use crate::helpers::*;
use crate::ids::CYCLOPS_ELECTROMANCER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cyclops Electromancer: When this creature enters, it deals X damage to target creature an opponent controls, where X is the number of instant and sorcery cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CYCLOPS_ELECTROMANCER, "Cyclops Electromancer", "{4}{R}", &["Cyclops", "Wizard"], 4, 2).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(instant_or_sorcery_in_your_graveyard()),
            },
        )
        .with_text("When this creature enters, it deals X damage to target creature an opponent controls, where X is the number of instant and sorcery cards in your graveyard."),
    )
}
