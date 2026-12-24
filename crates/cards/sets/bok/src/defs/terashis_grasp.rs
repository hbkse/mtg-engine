use crate::helpers::*;
use crate::ids::TERASHIS_GRASP;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Terashi's Grasp: Destroy target artifact or enchantment. You gain life equal to its mana value.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TERASHIS_GRASP, "Terashi's Grasp", "{2}{W}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(artifact_or_enchantment())],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::ManaValue,
                    },
                },
            ]),
        )
}
