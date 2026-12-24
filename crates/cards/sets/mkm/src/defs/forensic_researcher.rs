use crate::helpers::*;
use crate::ids::FORENSIC_RESEARCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forensic Researcher: {T}: Untap another target permanent you control.
// {T}, Collect evidence 3: Tap target creature you don't control. (To collect evidence 3, exile cards with total mana value 3 or greater from your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FORENSIC_RESEARCHER,
        "Forensic Researcher",
        "{2}{U}",
        &["Merfolk", "Detective"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().you_control().other(),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{T}: Untap another target permanent you control."),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::collect_evidence(3)],
            vec![TargetSpec::object(opponents_creatures())],
            Effect::Tap(Objects::Target(0)),
        )
        .with_text("{T}, Collect evidence 3: Tap target creature you don't control."),
    )
}
