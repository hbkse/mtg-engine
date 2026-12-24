use crate::ids::SOULQUAKE;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Soulquake: Return all creatures on the battlefield and all creature cards in graveyards to their owners' hands.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SOULQUAKE, "Soulquake", "{3}{U}{U}{B}{B}").spell(
        vec![],
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::creature(),
                ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
            ]),
        )),
    )
}
