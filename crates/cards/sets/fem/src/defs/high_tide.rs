use crate::ids::HIGH_TIDE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::{DelayedAt, TapsForMana};
use mtg_engine_core::target::*;

// High Tide: Until end of turn, whenever a player taps an Island for mana, that player adds an additional {U}.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HIGH_TIDE, "High Tide", "{U}").spell(
        vec![],
        // Rules 603.7b / 605.4a: "that player" is the one who tapped it.
        Effect::Delayed {
            at: DelayedAt::TapsForManaThisTurn(TapsForMana {
                who: Who::Any,
                what: ObjectFilter::permanent().subtype("Island"),
            }),
            effect: Box::new(Effect::ForEachPlayer {
                players: PlayerRef::Triggering,
                effect: Box::new(Effect::add_mana(ManaType::Blue)),
            }),
            targets: vec![],
            this_turn: true,
        },
    )
}
