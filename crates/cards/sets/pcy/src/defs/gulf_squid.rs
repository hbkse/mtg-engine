use crate::ids::GULF_SQUID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gulf Squid: When this creature enters, tap all lands target player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GULF_SQUID,
        "Gulf Squid",
        "{3}{U}",
        &["Squid", "Beast"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::attached_self()),
            vec![TargetSpec::player()],
            Effect::Tap(Objects::Matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .controlled_by_target(0),
            )),
        )
        .with_text("When this creature enters, tap all lands target player controls."),
    )
}
