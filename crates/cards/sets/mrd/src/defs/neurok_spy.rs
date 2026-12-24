use crate::ids::NEUROK_SPY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::ObjectFilter;

// Neurok Spy: This creature can't be blocked as long as defending player controls an artifact.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEUROK_SPY,
        "Neurok Spy",
        "{2}{U}",
        &["Human", "Rogue"],
        2,
        2,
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
