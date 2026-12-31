use crate::helpers::*;
use crate::ids::TANGLEWALKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::Predicate;

// Tanglewalker: Each creature you control can't be blocked as long as defending player controls an artifact land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TANGLEWALKER, "Tanglewalker", "{2}{G}", &["Dryad"], 2, 2)
        // Blockers are always the defending player's: a blocker whose controller
        // controls an artifact land can't block them.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: creatures_you_control(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature().whose_controller_controls(
                    land().with(Predicate::Type(vec![CardType::Artifact])),
                ),
            ),
        }))
}
