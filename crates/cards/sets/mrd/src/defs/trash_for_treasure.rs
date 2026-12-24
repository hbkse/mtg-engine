use crate::helpers::*;
use crate::ids::TRASH_FOR_TREASURE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Trash for Treasure: As an additional cost to cast this spell, sacrifice an artifact.
// Return target artifact card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRASH_FOR_TREASURE, "Trash for Treasure", "{2}{R}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            artifact().you_control(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Artifact)
                    .you_own(),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
}
