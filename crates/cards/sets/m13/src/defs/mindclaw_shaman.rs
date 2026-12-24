use crate::ids::MINDCLAW_SHAMAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Mindclaw Shaman: When this creature enters, target opponent reveals their hand. You may cast an instant or sorcery spell from among those cards without paying its mana cost.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::creature(
        MINDCLAW_SHAMAN,
        "Mindclaw Shaman",
        "{4}{R}",
        &["Lizard", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::Reveal(Objects::Matching(hand())),
                // Rule 608.2g: cast while the ability resolves.
                Effect::CastAnyNumber {
                    what: Objects::Matching(
                        hand().any_type(&[CardType::Instant, CardType::Sorcery]),
                    ),
                    free: true,
                    play_lands: false,
                    spells: None,
                    max_total_mana_value: None,
                    exiled_instead_of_graveyard: false,
                    max: Some(1),
                },
            ]),
        )
        .with_text("When this creature enters, target opponent reveals their hand. You may cast an instant or sorcery spell from among those cards without paying its mana cost."),
    )
}
