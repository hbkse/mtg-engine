use crate::ids::BESSIE_THE_DOCTORS_ROADSTER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bessie, the Doctor's Roadster: Haste
// Whenever Bessie attacks, another target legendary creature can't be blocked this turn.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BESSIE_THE_DOCTORS_ROADSTER, "Bessie, the Doctor's Roadster", "{2}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 4)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .supertype(Supertype::Legendary)
                        .other(),
                )],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("Whenever Bessie attacks, another target legendary creature can't be blocked this turn."),
        )
        .with_ability(Ability::crew(2))
}
