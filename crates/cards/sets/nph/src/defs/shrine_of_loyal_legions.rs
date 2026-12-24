use crate::helpers::*;
use crate::ids::SHRINE_OF_LOYAL_LEGIONS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Shrine of Loyal Legions: At the beginning of your upkeep and whenever you cast a white spell, put a charge counter on this artifact.
// {3}, {T}, Sacrifice this artifact: Create a 1/1 colorless Phyrexian Myr artifact creature token for each charge counter on this artifact.
pub fn card() -> CardDefinition {
    // The printed token data (a plain Myr) is shared with makers that don't
    // say Phyrexian, so this one is made as the text describes it
    // (rule 111.4).
    let myr = CardDefinition::creature_token("Phyrexian Myr", &[], &["Phyrexian", "Myr"], 1, 1)
        .also_type(CardType::Artifact);
    CardDefinition::artifact(SHRINE_OF_LOYAL_LEGIONS, "Shrine of Loyal Legions", "{2}")
        .with_ability(shrine_charge(Color::White))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::create_tokens_for(PlayerRef::Controller, myr, charge_counters()),
            )
            .with_text("{3}, {T}, Sacrifice this artifact: Create a 1/1 colorless Phyrexian Myr artifact creature token for each charge counter on this artifact."),
        )
}
