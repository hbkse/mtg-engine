use crate::helpers::*;
use crate::ids::ISPERIA_THE_INSCRUTABLE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Isperia the Inscrutable: Flying
// Whenever Isperia deals combat damage to a player, choose a card name. That player reveals their hand. If a card with the chosen name is revealed this way, search your library for a creature card with flying, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let their_hand = || ObjectFilter::card_in_hand().owned_by(ControllerFilter::TriggeringPlayer);
    CardDefinition::creature(
        ISPERIA_THE_INSCRUTABLE,
        "Isperia the Inscrutable",
        "{1}{W}{W}{U}{U}",
        &["Sphinx"],
        3,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::CardName),
                Effect::Reveal(Objects::Matching(their_hand())),
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: count(their_hand().chosen_name()),
                        n: 1,
                    },
                    Effect::search_library(
                        ObjectFilter::card_in_library()
                            .with_type(CardType::Creature)
                            .with_keyword(Keyword::Flying),
                        1,
                        CardDestination::Hand,
                    ),
                ),
            ]),
        )
        .with_text("Whenever Isperia deals combat damage to a player, choose a card name. That player reveals their hand. If a card with the chosen name is revealed this way, search your library for a creature card with flying, reveal it, put it into your hand, then shuffle."),
    )
}
