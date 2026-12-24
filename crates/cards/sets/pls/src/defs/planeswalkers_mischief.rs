use crate::helpers::*;
use crate::ids::PLANESWALKERS_MISCHIEF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayTerms, PlayUntil};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Planeswalker's Mischief: {3}{U}: Target opponent reveals a card at random from their hand. If it's an instant or sorcery card, exile it. You may cast it without paying its mana cost for as long as it remains exiled. At the beginning of the next end step, if you haven't cast it, return it to its owner's hand. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TargetPlayer(0));
    CardDefinition::enchantment(PLANESWALKERS_MISCHIEF, "Planeswalker's Mischief", "{2}{U}").with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(their_hand()),
                    filter: their_hand(),
                    count: 1,
                }.named("chosen"),
                Effect::Reveal(Objects::named("chosen")).named("revealed"),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("revealed"),
                        filter: ObjectFilter::card_in_hand()
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                    },
                    Effect::seq(vec![
                        Effect::exile(Objects::named("revealed")).named("exiled"),
                        Effect::MayPlay {
                            what: Objects::named("exiled"),
                            choose: None,
                            free: true,
                            until: PlayUntil::WhileExiled,
                            cast_only: true,
                            terms: PlayTerms::default(),
                        },
                        // "If you haven't cast it": once cast it's a new
                        // object (400.7), which this doesn't find.
                        at_next_end_step(Effect::ReturnToHand(Objects::named("exiled"))),
                    ]),
                ),
            ]),
        )
        .activate_only_as_sorcery()
        .with_text("{3}{U}: Target opponent reveals a card at random from their hand. If it's an instant or sorcery card, exile it. You may cast it without paying its mana cost for as long as it remains exiled. At the beginning of the next end step, if you haven't cast it, return it to its owner's hand. Activate only as a sorcery."),
    )
}
