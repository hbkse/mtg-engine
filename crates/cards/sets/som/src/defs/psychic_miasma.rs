use crate::helpers::*;
use crate::ids::PSYCHIC_MIASMA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::*;

// Psychic Miasma: Target player discards a card. If a land card is discarded this way, return Psychic Miasma to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PSYCHIC_MIASMA, "Psychic Miasma", "{1}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            discard_for(1, PlayerRef::Target(0)),
            Effect::when(
                Condition::Happened {
                    event: EventFilter::discarded(Who::Any)
                        .object(ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Land)),
                    window: Window::ThisResolution,
                },
                Effect::ReturnToHand(Objects::This),
            ),
        ]),
    )
}
