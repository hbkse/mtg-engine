use crate::helpers::mana;
use crate::ids::PARCEL_MYR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Parcel Myr: {2}, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PARCEL_MYR, "Parcel Myr", "{1}{U}", &["Clue", "Myr"], 2, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, Sacrifice this creature: Draw a card."),
        )
}
