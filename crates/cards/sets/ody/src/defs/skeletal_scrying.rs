use crate::ids::SKELETAL_SCRYING;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Together};

// Skeletal Scrying: As an additional cost to cast this spell, exile X cards from your graveyard.
// You draw X cards and you lose X life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SKELETAL_SCRYING, "Skeletal Scrying", "{X}{B}")
        .with_ability(Ability::AdditionalCost(Cost::ExileAnyNumber {
            filter: ObjectFilter::card_in_graveyard().you_own(),
            together: vec![Together::AtLeast(Amount::X), Together::AtMost(Amount::X)],
        }))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            ]),
        )
}
