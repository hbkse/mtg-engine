use crate::helpers::*;
use crate::ids::PALADIN_DANSE_STEEL_MAVERICK;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Paladin Danse, Steel Maverick: Vigilance, lifelink
// Exile Paladin Danse: Each creature you control that's an artifact or Human gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PALADIN_DANSE_STEEL_MAVERICK, "Paladin Danse, Steel Maverick", "{2}{W}", &["Synth", "Knight"], 3, 3)
        .also_type(CardType::Artifact)
        .legendary()
        .with_keywords(&[Keyword::Vigilance, Keyword::Lifelink])
        .with_ability(
            Ability::activated(
                vec![Cost::ExileThis],
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control().any_of(vec![
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                        ObjectFilter::permanent().subtype("Human"),
                    ])),
                    Keyword::Indestructible,
                ),
            )
            .with_text("Exile Paladin Danse: Each creature you control that's an artifact or Human gains indestructible until end of turn."),
        )
}
