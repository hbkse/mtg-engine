use crate::helpers::*;
use crate::ids::MARUT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Marut: Trample
// When this creature enters, if mana from a Treasure was spent to cast it, create a Treasure token for each mana from a Treasure spent to cast it. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    let treasure_mana = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::ManaFromSourcesSpentToCast(ObjectFilter::permanent().subtype("Treasure")),
    };
    CardDefinition::creature(MARUT, "Marut", "{8}", &["Construct"], 7, 7)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered_if(
                Trigger::this_enters(),
                Condition::AmountAtLeast {
                    amount: treasure_mana(),
                    n: 1,
                },
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("clb", token_ids::TREASURE),
                    treasure_mana(),
                ),
            )
            .with_text("When this creature enters, if mana from a Treasure was spent to cast it, create a Treasure token for each mana from a Treasure spent to cast it."),
        )
}
