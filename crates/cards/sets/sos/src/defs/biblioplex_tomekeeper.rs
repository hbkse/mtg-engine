use crate::ids::BIBLIOPLEX_TOMEKEEPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Biblioplex Tomekeeper: When this creature enters, choose up to one —
// • Target creature becomes prepared. (Only creatures with prepare spells can become prepared.)
// • Target creature becomes unprepared.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BIBLIOPLEX_TOMEKEEPER, "Biblioplex Tomekeeper", "{4}")
        .also_type(Creature)
        .with_subtypes(&["Construct"])
        .with_pt(3, 4)
        .with_ability(
            Ability::triggered_modal(
                Trigger::this_enters(),
                None,
                vec![
                    (
                        vec![TargetSpec::creature()],
                        Effect::BecomePrepared(Objects::Target(0)),
                    ),
                    (
                        vec![TargetSpec::creature()],
                        Effect::Unprepare(Objects::Target(0)),
                    ),
                ],
                false,
            )
            .choosing_up_to()
            .with_text("When this creature enters, choose up to one —"),
        )
}
