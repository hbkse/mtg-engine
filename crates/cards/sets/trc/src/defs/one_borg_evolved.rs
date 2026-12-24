use crate::helpers::*;
use crate::ids::ONE_BORG_EVOLVED;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::Predicate;

// One, Borg Evolved: Artifact creatures you control have flying, double strike, vigilance, menace, lifelink, and ward {2}.
pub fn card() -> CardDefinition {
    let artifact_creatures =
        || creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]));
    CardDefinition::creature(
        ONE_BORG_EVOLVED,
        "One, Borg Evolved",
        "{4}{W}{U}{B}",
        &["Borg", "Artificer"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(Ability::grant(artifact_creatures(), Keyword::Flying))
    .with_ability(Ability::grant(artifact_creatures(), Keyword::DoubleStrike))
    .with_ability(Ability::grant(artifact_creatures(), Keyword::Vigilance))
    .with_ability(Ability::grant(artifact_creatures(), Keyword::Menace))
    .with_ability(Ability::grant(artifact_creatures(), Keyword::Lifelink))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: artifact_creatures(),
        ability: Box::new(Ability::ward("{2}", 0)),
    }))
}
