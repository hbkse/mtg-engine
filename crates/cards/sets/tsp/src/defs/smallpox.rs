use crate::helpers::*;
use crate::ids::SMALLPOX;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Smallpox: Each player loses 1 life, discards a card, sacrifices a creature of their choice, then sacrifices a land of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SMALLPOX, "Smallpox", "{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 101.4: each player chooses, then all do it at the same
            // time (the creatures are sacrificed together, then the lands).
            lose(1, PlayerRef::EachPlayer),
            discard_for(1, PlayerRef::EachPlayer),
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
            Effect::PlayerSacrifices {
                player: PlayerRef::EachPlayer,
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                count: Amount::Fixed(1),
            },
        ]),
    )
}
