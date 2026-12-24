use crate::helpers::*;
use crate::ids::BURIED_RUIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Buried Ruin: {T}: Add {C}.
// {2}, {T}, Sacrifice this land: Return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(BURIED_RUIN, "Buried Ruin")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Artifact)
                        .you_control(),
                )],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{2}, {T}, Sacrifice this land: Return target artifact card from your graveyard to your hand."),
        )
}
