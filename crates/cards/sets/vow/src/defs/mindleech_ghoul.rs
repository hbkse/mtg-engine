use crate::ids::MINDLEECH_GHOUL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Mindleech Ghoul: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, each opponent exiles a card from their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDLEECH_GHOUL,
        "Mindleech Ghoul",
        "{1}{B}",
        &["Zombie"],
        2,
        2,
    )
    .with_ability(Ability::exploit())
    .with_ability(
        Ability::triggered(
            Trigger::exploits(ObjectFilter::creature()),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::EachOpponent,
                from: CardSource::HandOf(PlayerRef::EachOpponent),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text(
            "When this creature exploits a creature, each opponent exiles a card from their hand.",
        ),
    )
}
