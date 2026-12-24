use crate::ids::NETHER_SHADOW;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Nether Shadow: Haste
// At the beginning of your upkeep, if this card is in your graveyard with three or more creature cards above it, you may put this card onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NETHER_SHADOW, "Nether Shadow", "{B}{B}", &["Spirit"], 1, 1)
        .with_keywords(&[Haste])
        .with_ability(
            // Rule 113.6k: it works from the graveyard; rule 603.4: an
            // intervening "if"; rule 404.2: the cards above it were put
            // there after it (0 when it isn't in a graveyard).
            Ability::triggered_from_graveyard(
                Trigger::your_upkeep(),
                Some(Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::CardsAboveIt(
                            ObjectFilter::card_in_graveyard().with_type(Creature),
                        ),
                    },
                    n: 3,
                }),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::This,
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                },
            )
            .with_text("At the beginning of your upkeep, if this card is in your graveyard with three or more creature cards above it, you may put this card onto the battlefield."),
        )
}
