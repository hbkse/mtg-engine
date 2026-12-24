use crate::ids::YOU_COME_TO_THE_GNOLL_CAMP;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// You Come to the Gnoll Camp: Choose one —
// • Intimidate Them — Up to two target creatures can't block this turn.
// • Fend Them Off — Target creature gets +3/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        YOU_COME_TO_THE_GNOLL_CAMP,
        "You Come to the Gnoll Camp",
        "{1}{R}",
    )
    .modal(vec![
        (
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::restrict(Objects::EachTarget, Restriction::CantBlock),
        ),
        (vec![TargetSpec::creature()], Effect::pump(0, 3, 1)),
    ])
}
