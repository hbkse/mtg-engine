use crate::helpers::*;
use crate::ids::SARINTH_GREATWURM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Sarinth Greatwurm: Trample
// Whenever a land enters, create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SARINTH_GREATWURM,
        "Sarinth Greatwurm",
        "{4}{R}{G}",
        &["Wurm"],
        7,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().with_type(CardType::Land)),
            vec![],
            create_powerstones(1),
        )
        .with_text("Whenever a land enters, create a tapped Powerstone token."),
    )
}
