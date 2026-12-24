use crate::ids::PARASITIC_IMPLANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Parasitic Implant: Enchant creature
// At the beginning of your upkeep, enchanted creature's controller sacrifices it and you create a 1/1 colorless Phyrexian Myr artifact creature token.
pub fn card() -> CardDefinition {
    // The printed token data (a plain Myr) is shared with makers that don't
    // say Phyrexian, so this one is made as the text describes it
    // (rule 111.4).
    let myr = CardDefinition::creature_token("Phyrexian Myr", &[], &["Phyrexian", "Myr"], 1, 1)
        .also_type(CardType::Artifact);
    CardDefinition::aura(
        PARASITIC_IMPLANT,
        "Parasitic Implant",
        "{3}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::its_controller_sacrifices(Objects::Attached),
                Effect::create_tokens(myr, 1),
            ]),
        )
        .with_text("At the beginning of your upkeep, enchanted creature's controller sacrifices it and you create a 1/1 colorless Phyrexian Myr artifact creature token."),
    )
}
