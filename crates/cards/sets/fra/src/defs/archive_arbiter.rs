use crate::ids::ARCHIVE_ARBITER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Archive Arbiter: Flying. When this creature enters, choose one — • Destroy target noncreature, nonland permanent. • You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ARCHIVE_ARBITER, "Archive Arbiter", "{6}", &["Sphinx"], 4, 4)
        .also_type(Artifact)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered_modal(
                Trigger::this_enters(),
                None,
                vec![
                    (
                        vec![TargetSpec::object(
                            ObjectFilter::permanent()
                                .not_type(Creature)
                                .not_type(Land),
                        )],
                        Effect::Destroy(Objects::Target(0)),
                    ),
                    (vec![], Effect::gain_life(4)),
                ],
                false,
            )
            .with_text("When this creature enters, choose one —\n• Destroy target noncreature, nonland permanent.\n• You gain 4 life."),
        )
}
