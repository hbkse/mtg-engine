use crate::helpers::*;
use crate::ids::FEDERATION_FIELD_MEDIC;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Federation Field Medic: Vigilance
// When this creature enters, choose one —
// • Put a +1/+1 counter on target creature. It gains vigilance until end of turn.
// • Draw a card if you control a permanent with a counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEDERATION_FIELD_MEDIC,
        "Federation Field Medic",
        "{3}{W}",
        &["Human", "Doctor"],
        3,
        2,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        plus_counter(0),
                        Effect::gain_keyword(Objects::Target(0), Vigilance),
                    ]),
                ),
                (
                    vec![],
                    Effect::when(
                        you_control_one(ObjectFilter::permanent().with_any_counter()),
                        Effect::draw(1),
                    ),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put a +1/+1 counter on target creature. It gains vigilance until end of turn.\n• Draw a card if you control a permanent with a counter on it."),
    )
}
