use crate::ids::RAGGED_SHORT_SPEAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Ragged Short Spear: When this Equipment enters, you may discard a card. If you do, draw two cards.
// Equipped creature gets +2/+0.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RAGGED_SHORT_SPEAR, "Ragged Short Spear", "{1}{R}", "{3}")
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(2))),
                otherwise: None,
            })
            .with_text(
                "When this Equipment enters, you may discard a card. If you do, draw two cards.",
            ),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
}
