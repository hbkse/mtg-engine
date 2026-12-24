use crate::helpers::*;
use crate::ids::LILIANAS_TRIUMPH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Liliana's Triumph: Each opponent sacrifices a creature of their choice. If you control a Liliana planeswalker, each opponent also discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(LILIANAS_TRIUMPH, "Liliana's Triumph", "{1}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature(),
                count: Amount::Fixed(1),
            },
            Effect::when(
                control_at_least(planeswalkers_you_control().subtype("Liliana"), 1),
                discard_for(1, PlayerRef::EachOpponent),
            ),
        ]),
    )
}
