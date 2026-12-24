use crate::helpers::*;
use crate::ids::ANCESTRAL_TRIBUTE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Ancestral Tribute: You gain 2 life for each card in your graveyard.
// Flashback {9}{W}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ANCESTRAL_TRIBUTE, "Ancestral Tribute", "{5}{W}{W}")
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(
                    Box::new(count(ObjectFilter::card_in_graveyard().you_control())),
                    2,
                ),
            },
        )
        .with_ability(Ability::flashback("{9}{W}{W}{W}"))
}
