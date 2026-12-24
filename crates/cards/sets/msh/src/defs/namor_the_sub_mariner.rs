use crate::helpers::*;
use crate::ids::NAMOR_THE_SUB_MARINER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Namor the Sub-Mariner: Flying
// Namor's power is equal to the number of Merfolk you control.
// Whenever you cast a noncreature spell with one or more blue mana symbols in its mana cost, create that many 1/1 blue Merfolk creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAMOR_THE_SUB_MARINER,
        "Namor the Sub-Mariner",
        "{1}{U}{U}",
        &["Mutant", "Merfolk", "Villain"],
        0,
        4,
    )
    .legendary()
    .star_pt(true, false)
    .with_keywords(&[Flying])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
        power: count(ObjectFilter::permanent().subtype("Merfolk").you_control()),
        toughness: Amount::Fixed(4),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell().with_mana_symbol(Color::Blue)),
            vec![],
            // "that many" is its blue mana symbols (rule 107.4).
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("msh", token_ids::MERFOLK_1_1_BLUE)),
                count: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::ManaSymbols(Color::Blue),
                },
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Whenever you cast a noncreature spell with one or more blue mana symbols in its mana cost, create that many 1/1 blue Merfolk creature tokens."),
    )
}
