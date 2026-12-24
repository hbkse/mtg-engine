use crate::helpers::*;
use crate::ids::TRAXOS_SCOURGE_OF_KROOG;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Traxos, Scourge of Kroog: Trample
// Traxos enters tapped and doesn't untap during your untap step.
// Whenever you cast a historic spell, untap Traxos. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAXOS_SCOURGE_OF_KROOG,
        "Traxos, Scourge of Kroog",
        "{4}",
        &["Dragon", "Construct"],
        7,
        7,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::enters_tapped())
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::DoesntUntap,
    }))
    .with_ability(
        Ability::triggered(historic_spell_cast(), vec![], Effect::Untap(Objects::This))
            .with_text("Whenever you cast a historic spell, untap Traxos."),
    )
}
