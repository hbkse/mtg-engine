use crate::ids::FAULTGRINDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Faultgrinder: Trample
// When this creature enters, destroy target land.
// Evoke {4}{R} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it enters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FAULTGRINDER, "Faultgrinder", "{6}{R}", &["Elemental"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Land),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature enters, destroy target land."),
        )
        .evoke("{4}{R}")
}
