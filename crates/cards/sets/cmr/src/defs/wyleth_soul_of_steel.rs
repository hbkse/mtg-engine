use crate::ids::WYLETH_SOUL_OF_STEEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wyleth, Soul of Steel: Trample
// Whenever Wyleth attacks, draw a card for each Aura and Equipment attached to it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WYLETH_SOUL_OF_STEEL,
        "Wyleth, Soul of Steel",
        "{1}{R}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_attacks(Effect::DrawCards {
            player: PlayerRef::Controller,
            // Rule 608.2h: as it last existed, once it has left.
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::AttachedWhenItLeft(
                    ObjectFilter::permanent()
                        .subtype("Aura")
                        .subtype("Equipment"),
                ),
            },
        })
        .with_text(
            "Whenever Wyleth attacks, draw a card for each Aura and Equipment attached to it.",
        ),
    )
}
