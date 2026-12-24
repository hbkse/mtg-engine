use crate::ids::MYR_SIRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Myr Sire: When this creature dies, create a 1/1 colorless Phyrexian Myr artifact creature token.
pub fn card() -> CardDefinition {
    // The printed token data (a plain Myr) is shared with makers that don't
    // say Phyrexian, so this one is made as the text describes it
    // (rule 111.4).
    let myr = CardDefinition::creature_token("Phyrexian Myr", &[], &["Phyrexian", "Myr"], 1, 1)
        .also_type(CardType::Artifact);
    CardDefinition::creature(MYR_SIRE, "Myr Sire", "{2}", &["Phyrexian", "Myr"], 1, 1)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_dies(Effect::create_tokens(myr, 1)).with_text(
                "When this creature dies, create a 1/1 colorless Phyrexian Myr artifact creature token.",
            ),
        )
}
