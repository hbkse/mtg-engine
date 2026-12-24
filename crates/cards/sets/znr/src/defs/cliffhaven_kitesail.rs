use crate::ids::CLIFFHAVEN_KITESAIL;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cliffhaven Kitesail: When this Equipment enters, attach it to target creature you control.
// Equipped creature has flying.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(CLIFFHAVEN_KITESAIL, "Cliffhaven Kitesail", "{1}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
}
