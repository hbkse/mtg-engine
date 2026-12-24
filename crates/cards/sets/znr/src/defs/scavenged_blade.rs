use crate::ids::SCAVENGED_BLADE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scavenged Blade: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +2/+0.
// Equip {2}{R}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SCAVENGED_BLADE, "Scavenged Blade", "{1}{R}", "{2}{R}")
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
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
}
