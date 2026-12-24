use crate::ids::RAKDOS_AUGERMAGE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Rakdos Augermage: First strike
// {T}: Reveal your hand and discard a card of target opponent's choice. Then that player reveals their hand and discards a card of your choice. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let my_hand = || ObjectFilter::card_in_hand().you_own();
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::creature(
        RAKDOS_AUGERMAGE,
        "Rakdos Augermage",
        "{B}{B}{R}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::Tap],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Reveal(Objects::Matching(my_hand())),
                // Rule 608.2d: the opponent chooses which of your cards.
                Effect::choose_objects(PlayerRef::Target(0), my_hand(), 1).named("chosen"),
                Effect::DiscardObjects(Objects::named("chosen")),
                Effect::Reveal(Objects::Matching(their_hand())),
                Effect::choose_objects(PlayerRef::Controller, their_hand(), 1).named("picked"),
                Effect::DiscardObjects(Objects::named("picked")),
            ]),
        )
        .with_text("{T}: Reveal your hand and discard a card of target opponent's choice. Then that player reveals their hand and discards a card of your choice. Activate only as a sorcery."),
    )
}
