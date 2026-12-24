use crate::ids::SAMI_WILDCAT_CAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Sami, Wildcat Captain: Double strike, vigilance
// Spells you cast have affinity for artifacts. (They cost {1} less to cast for each artifact you control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMI_WILDCAT_CAPTAIN,
        "Sami, Wildcat Captain",
        "{4}{R}{W}",
        &["Human", "Artificer", "Rogue"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike, Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell(),
        ability: Box::new(Ability::Affinity(
            ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .you_control(),
        )),
    }))
}
