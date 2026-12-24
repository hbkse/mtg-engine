use crate::ids::BUBBLING_MUCK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::{DelayedAt, TapsForMana};
use mtg_engine_core::target::*;

// Bubbling Muck: Until end of turn, whenever a player taps a Swamp for mana, that player adds an additional {B}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BUBBLING_MUCK, "Bubbling Muck", "{B}").spell(
        vec![],
        // Rules 603.7b / 605.4a: "that player" is the one who tapped it.
        Effect::Delayed {
            at: DelayedAt::TapsForManaThisTurn(TapsForMana {
                who: Who::Any,
                what: ObjectFilter::permanent().subtype("Swamp"),
            }),
            effect: Box::new(Effect::ForEachPlayer {
                players: PlayerRef::Triggering,
                effect: Box::new(Effect::add_mana(ManaType::Black)),
            }),
            targets: vec![],
            this_turn: true,
        },
    )
}
