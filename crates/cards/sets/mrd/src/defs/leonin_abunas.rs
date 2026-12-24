use crate::ids::LEONIN_ABUNAS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Hexproof;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Leonin Abunas: Artifacts you control have hexproof. (They can't be the targets of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    let artifacts = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(
        LEONIN_ABUNAS,
        "Leonin Abunas",
        "{3}{W}",
        &["Cat", "Cleric"],
        2,
        5,
    )
    .with_ability(Ability::grant(artifacts().you_control(), Hexproof))
    // it resolves.
}
