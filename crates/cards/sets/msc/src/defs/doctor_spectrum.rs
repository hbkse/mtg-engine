use crate::helpers::*;
use crate::ids::DOCTOR_SPECTRUM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Doctor Spectrum: Flying
// When Doctor Spectrum enters, choose one —
// • Create a 0/4 colorless Wall creature token with defender.
// • Put a +1/+1 counter on each other Hero you control.
// • Destroy target enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOCTOR_SPECTRUM,
        "Doctor Spectrum",
        "{3}{W}{W}",
        &["Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("msc", token_ids::WALL_0_4_COLORLESS_DEFENDER), 1),
                ),
                (
                    vec![],
                    plus_one_counter_on(Objects::Matching(
                        ObjectFilter::permanent()
                            .subtype("Hero")
                            .you_control()
                            .other(),
                    )),
                ),
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
            ],
            false,
        )
        .with_text("When Doctor Spectrum enters, choose one —\n• Create a 0/4 colorless Wall creature token with defender.\n• Put a +1/+1 counter on each other Hero you control.\n• Destroy target enchantment."),
    )
}
