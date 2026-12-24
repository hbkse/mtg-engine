use crate::ids::TOLUZ_CLEVER_CONDUCTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Toluz, Clever Conductor: When Toluz enters, it connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// Whenever you discard one or more cards, exile them from your graveyard.
// When Toluz dies, put the cards exiled with it into their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOLUZ_CLEVER_CONDUCTOR,
        "Toluz, Clever Conductor",
        "{W/U}{U}{U/B}",
        &["Human", "Rogue"],
        3,
        1,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::connive()).with_text("When Toluz enters, it connives."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::discarded(Who::You).object(ObjectFilter::in_zone(FilterZone::Any)),
            ),
            vec![],
            // "Them" where they are now: only the discarded cards in your
            // graveyard (one discarded into exile by madness is left alone).
            Effect::ExileWithSource(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .among(Objects::named("them")),
            )),
        )
        .with_text("Whenever you discard one or more cards, exile them from your graveyard."),
    )
    .with_ability(
        Ability::when_dies(Effect::ReturnToHand(Objects::ExiledWithThis))
            .with_text("When Toluz dies, put the cards exiled with it into their owner's hand."),
    )
}
