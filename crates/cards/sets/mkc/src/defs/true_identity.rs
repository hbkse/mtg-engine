use crate::ids::TRUE_IDENTITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// True Identity: Whenever this enchantment or another permanent you control is turned face up, scry 1, then draw a card. This ability triggers only once each turn.
// Disguise {W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TRUE_IDENTITY, "True Identity", "{1}{W}")
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::On(
                    EventFilter::new(EventKind::TurnedFaceUp)
                        .object(ObjectFilter::permanent().you_control()),
                ),
                vec![],
                Effect::seq(vec![Effect::Scry(Amount::Fixed(1)), Effect::draw(1)]),
            )
            .with_text("Whenever this enchantment or another permanent you control is turned face up, scry 1, then draw a card. This ability triggers only once each turn."),
        )
        .with_ability(Ability::disguise("{W}"))
}
