use crate::helpers::*;
use crate::ids::ORGANIC_AVULSION_UNIT;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::Predicate;

// Organic Avulsion Unit: {2}: Artifact creatures you control gain menace until end of turn. (A creature with menace can't be blocked except by two or more creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORGANIC_AVULSION_UNIT,
        "Organic Avulsion Unit",
        "{2}{B}",
        &["Borg"],
        2,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(
                    creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                ),
                Keyword::Menace,
            ),
        )
        .with_text("{2}: Artifact creatures you control gain menace until end of turn. (A creature with menace can't be blocked except by two or more creatures.)"),
    )
}
