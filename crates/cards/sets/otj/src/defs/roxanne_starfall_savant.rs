use crate::helpers::*;
use crate::ids::ROXANNE_STARFALL_SAVANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Roxanne, Starfall Savant: Whenever Roxanne enters or attacks, create a tapped colorless artifact token named Meteorite with "When this token enters, it deals 2 damage to any target" and "{T}: Add one mana of any color."
// Whenever you tap an artifact token for mana, add one mana of any type that artifact token produced.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROXANNE_STARFALL_SAVANT,
        "Roxanne, Starfall Savant",
        "{3}{R}{G}",
        &["Cat", "Druid"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("otj", token_ids::METEORITE)),
                count: Amount::Fixed(1),
                tapped: true,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("Whenever Roxanne enters or attacks, create a tapped colorless artifact token named Meteorite with \"When this token enters, it deals 2 damage to any target\" and \"{T}: Add one mana of any color.\""),
    )
    .with_ability(
        Ability::triggered(
            Trigger::TappedForMana(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .token(true)
                    .you_control(),
            ),
            vec![],
            Effect::produce(ManaProduce::OneOfTypesProduced),
        )
        .with_text("Whenever you tap an artifact token for mana, add one mana of any type that artifact token produced."),
    )
}
