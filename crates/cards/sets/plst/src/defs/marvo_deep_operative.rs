use crate::ids::MARVO_DEEP_OPERATIVE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Marvo, Deep Operative: Whenever Marvo attacks, clash with defending player. (Each clashing player reveals the top card of their library, then puts that card on their choice of the top or bottom. A player wins if their card had a greater mana value.)
// Whenever you win a clash, draw a card. Then you may cast a spell from your hand with mana value 8 or less without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARVO_DEEP_OPERATIVE,
        "Marvo, Deep Operative",
        "{3}{U}{B}",
        &["Octopus", "Rogue"],
        1,
        8,
    )
    .legendary()
    .with_ability(
        // Rule 506.2: the defending player is the one opponent.
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::clash())
            .with_text("Whenever Marvo attacks, clash with defending player."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::clashes(Who::You, true),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                // Rule 608.2g: cast while the ability resolves.
                Effect::CastAnyNumber {
                    what: Objects::Matching(ObjectFilter::card_in_hand().you_own()),
                    free: true,
                    play_lands: false,
                    spells: Some(ObjectFilter::spell().max_mana_value(8)),
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                    max: Some(1),
                },
            ]),
        )
        .with_text("Whenever you win a clash, draw a card. Then you may cast a spell from your hand with mana value 8 or less without paying its mana cost."),
    )
}
