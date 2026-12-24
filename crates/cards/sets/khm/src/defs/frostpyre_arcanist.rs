use crate::helpers::*;
use crate::ids::FROSTPYRE_ARCANIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Frostpyre Arcanist: This spell costs {1} less to cast if you control a Giant or a Wizard.
// When this creature enters, search your library for an instant or sorcery card with the same name as a card in your graveyard, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FROSTPYRE_ARCANIST,
        "Frostpyre Arcanist",
        "{4}{U}",
        &["Giant", "Wizard"],
        2,
        5,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: None,
        condition: Some(Condition::AmountAtLeast {
            amount: count(
                ObjectFilter::permanent()
                    .subtype("Giant")
                    .subtype("Wizard")
                    .you_control(),
            ),
            n: 1,
        }),
    })
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            // "The same name as a card in your graveyard": not a different
            // name from every card there.
            Effect::search_library(
                ObjectFilter::card_in_library()
                    .any_type(&[CardType::Instant, CardType::Sorcery])
                    .with(
                        Predicate::Not(Box::new(Predicate::DifferentNameFrom(Box::new(
                            ObjectFilter::card_in_graveyard().you_own(),
                        )))),
                    ),
                1,
                CardDestination::Hand,
            ),
        )
        .with_text("When this creature enters, search your library for an instant or sorcery card with the same name as a card in your graveyard, reveal it, put it into your hand, then shuffle."),
    )
}
