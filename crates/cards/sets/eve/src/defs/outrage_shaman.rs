use crate::helpers::*;
use crate::ids::OUTRAGE_SHAMAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Outrage Shaman: Chroma — When this creature enters, it deals damage to target creature equal to the number of red mana symbols in the mana costs of permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OUTRAGE_SHAMAN,
        "Outrage Shaman",
        "{3}{R}{R}",
        &["Goblin", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: chroma_of_your_permanents(Color::Red),
            },
        )
        .with_text("Chroma — When this creature enters, it deals damage to target creature equal to the number of red mana symbols in the mana costs of permanents you control."),
    )
}
