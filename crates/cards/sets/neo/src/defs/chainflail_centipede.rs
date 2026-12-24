use crate::ids::CHAINFLAIL_CENTIPEDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Chainflail Centipede: Whenever this creature or equipped creature attacks, it gets +2/+0 until end of turn.
// Reconfigure {2} ({2}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAINFLAIL_CENTIPEDE,
        "Chainflail Centipede",
        "{2}{B}",
        &["Equipment", "Insect"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::permanent().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::attached(),
            ])),
            vec![],
            Effect::pump(Objects::Triggering, 2, 0),
        )
        .with_text(
            "Whenever this creature or equipped creature attacks, it gets +2/+0 until end of turn.",
        ),
    )
    .with_reconfigure("{2}")
}
