use crate::ids::TRAGIC_POET;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tragic Poet: {T}, Sacrifice this creature: Return target enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRAGIC_POET, "Tragic Poet", "{W}", &["Human"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Enchantment)
                    .you_own(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{T}, Sacrifice this creature: Return target enchantment card from your graveyard to your hand."),
    )
}
