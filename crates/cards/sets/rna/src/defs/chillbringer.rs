use crate::helpers::*;
use crate::ids::CHILLBRINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Chillbringer: Flying
// When this creature enters, tap target creature an opponent controls. It doesn't untap during its controller's next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHILLBRINGER, "Chillbringer", "{4}{U}", &["Elemental"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature())],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::doesnt_untap_during_next_untap_step(Objects::Target(0), None),
                ]),
            )
            .with_text("When this creature enters, tap target creature an opponent controls. It doesn't untap during its controller's next untap step."),
        )
}
