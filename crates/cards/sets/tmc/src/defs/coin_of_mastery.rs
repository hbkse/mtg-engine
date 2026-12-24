use crate::helpers::*;
use crate::ids::COIN_OF_MASTERY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Coin of Mastery: Each creature you control enters with an additional +1/+1 counter on it for each mana from an artifact source spent to cast it.
// {T}: Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COIN_OF_MASTERY, "Coin of Mastery", "{4}")
        // Rules 614.1c / 122.6a / 601.2h: counted for each creature entering.
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: creatures_you_control(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Quantity {
                of: Objects::Affected,
                what: Quantity::ManaFromSourcesSpentToCast(
                    ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                ),
            },
            condition: None,
        }))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::create_tokens(token("tmc", token_ids::TREASURE), 1),
            )
            .with_text("{T}: Create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        )
}
