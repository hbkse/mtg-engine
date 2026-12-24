use crate::ids::INEVITABLE_BETRAYAL;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Inevitable Betrayal: Suspend 3—{1}{U}{U} (Rather than cast this card from your hand, pay {1}{U}{U} and exile it with three time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
// Search target opponent's library for a creature card and put that card onto the battlefield under your control. Then that player shuffles.
pub fn card() -> CardDefinition {
    // No mana cost (rules 202.1b, 118.6); its color comes from its color
    // indicator (204).
    CardDefinition::sorcery(INEVITABLE_BETRAYAL, "Inevitable Betrayal", "")
        .with_color_indicator(&[Color::Blue])
        .spell(
            vec![TargetSpec::opponent()],
            // Rule 701.23b: a search for a card with a stated quality may
            // find nothing. The chooser (you) controls what enters.
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::LibraryOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        )
        .suspend(3, "{1}{U}{U}")
}
