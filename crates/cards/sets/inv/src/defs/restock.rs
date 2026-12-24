use crate::ids::RESTOCK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Restock: Return two target cards from your graveyard to your hand. Exile Restock.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RESTOCK, "Restock", "{3}{G}{G}").spell(
        // Rule 601.2c: one instance of "target" taking two different cards.
        vec![
            TargetSpec::object(ObjectFilter::card_in_graveyard().you_own())
                .exactly(Amount::Fixed(2)),
        ],
        Effect::seq(vec![
            Effect::ReturnToHand(Objects::EachTarget),
            Effect::exile(Objects::This),
        ]),
    )
}
