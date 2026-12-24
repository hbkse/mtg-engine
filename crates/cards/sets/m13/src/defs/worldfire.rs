use crate::ids::WORLDFIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Worldfire: Exile all permanents. Exile all cards from all hands and graveyards. Each player's life total becomes 1.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WORLDFIRE, "Worldfire", "{6}{R}{R}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::Matching(ObjectFilter::permanent())),
            Effect::exile(Objects::Matching(
                ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::card_in_hand(),
                    ObjectFilter::card_in_graveyard(),
                ]),
            )),
            // Rule 119.5: a life total becoming a number.
            Effect::SetLifeTotal {
                player: PlayerRef::EachPlayer,
                amount: Amount::Fixed(1),
            },
        ]),
    )
}
