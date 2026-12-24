use crate::helpers::*;
use crate::ids::MECHANICAL_GLIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mechanical Glider: When this Equipment enters, attach it to target creature you control.
// Equipped creature has flying. (It can't be blocked except by creatures with flying or reach.)
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MECHANICAL_GLIDER, "Mechanical Glider", "{1}", "{2}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creatures_you_control())],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Flying))
}
