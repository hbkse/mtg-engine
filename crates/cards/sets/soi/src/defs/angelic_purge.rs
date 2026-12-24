use crate::ids::ANGELIC_PURGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Angelic Purge: As an additional cost to cast this spell, sacrifice a permanent.
// Exile target artifact, creature, or enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANGELIC_PURGE, "Angelic Purge", "{2}{W}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent().you_control(),
        )))
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
            ]))],
            Effect::exile(Objects::Target(0)),
        )
}
