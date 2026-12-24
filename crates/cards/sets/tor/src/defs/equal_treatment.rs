use crate::ids::EQUAL_TREATMENT;
use mtg_engine_core::ability::Instead;
use mtg_engine_core::ability::ProposedEvent;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Equal Treatment: If any source would deal 1 or more damage to a permanent or player this turn, it deals 2 damage to that permanent or player instead.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(EQUAL_TREATMENT, "Equal Treatment", "{1}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::player_gets(
                PlayerRef::Controller,
                StaticAbility::Replace {
                    event: ProposedEvent::damage_dealt(
                        ObjectFilter::in_zone(FilterZone::Any),
                        None,
                        None,
                    ),
                    instead: Instead::SetTo(Amount::Fixed(2)),
                },
            ),
            Effect::draw(1),
        ]),
    )
}
