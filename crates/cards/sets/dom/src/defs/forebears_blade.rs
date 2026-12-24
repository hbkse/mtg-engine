use crate::ids::FOREBEARS_BLADE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forebear's Blade: Equipped creature gets +3/+0 and has vigilance and trample.
// Whenever equipped creature dies, attach this Equipment to target creature you control.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(FOREBEARS_BLADE, "Forebear's Blade", "{3}", "{3}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Trample))
        .with_ability(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached()),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("Whenever equipped creature dies, attach this Equipment to target creature you control."),
        )
}
