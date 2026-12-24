use crate::helpers::*;
use crate::ids::NECROPOLIS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;

// Necropolis: Defender
// Exile a creature card from your graveyard: Put X +0/+1 counters on this creature, where X is the exiled card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NECROPOLIS, "Necropolis", "{5}", &["Wall"], 0, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![Cost::ExileMatching(creature_card_in_your_graveyard())],
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::power_toughness(0, 1),
                    count: Amount::Quantity {
                        of: Objects::ExiledForCost,
                        what: Quantity::ManaValue,
                    },
                },
            )
            .with_text("Exile a creature card from your graveyard: Put X +0/+1 counters on this creature, where X is the exiled card's mana value."),
        )
}
