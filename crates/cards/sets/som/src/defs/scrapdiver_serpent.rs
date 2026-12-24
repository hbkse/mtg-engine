use crate::ids::SCRAPDIVER_SERPENT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Scrapdiver Serpent: This creature can't be blocked as long as defending player controls an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCRAPDIVER_SERPENT,
        "Scrapdiver Serpent",
        "{5}{U}{U}",
        &["Serpent"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        // Blockers are always the defending player's: a blocker whose
        // controller controls an artifact can't block it.
        restriction: Restriction::CantBeBlockedBy(
            ObjectFilter::creature()
                .whose_controller_controls(ObjectFilter::permanent().with_type(CardType::Artifact)),
        ),
    }))
}
