use crate::ids::FLOWSTONE_FLOOD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flowstone Flood: Buyback—Pay 3 life, Discard a card at random. (You may pay 3 life and discard a card at random in addition to any other costs as you cast this spell. If you do, put this card into your hand as it resolves.)
// Destroy target land.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLOWSTONE_FLOOD, "Flowstone Flood", "{3}{R}")
        .with_ability(Ability::buyback_with(vec![
            Cost::PayLife(3),
            Cost::DiscardAtRandom,
        ]))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
}
