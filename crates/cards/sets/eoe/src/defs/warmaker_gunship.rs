use crate::helpers::*;
use crate::ids::WARMAKER_GUNSHIP;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Warmaker Gunship: When this Spacecraft enters, it deals damage equal to the number of artifacts you control to target creature an opponent controls.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 6+.)
// 6+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WARMAKER_GUNSHIP, "Warmaker Gunship", "{2}{R}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: artifacts_you_control(),
                },
            )
            .with_text("When this Spacecraft enters, it deals damage equal to the number of artifacts you control to target creature an opponent controls."),
        )
        .with_ability(Ability::station())
        .station_symbol(6, vec![Ability::Keyword(Keyword::Flying)], true)
}
