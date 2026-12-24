use crate::ids::REVERSE_THE_POLARITY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Reverse the Polarity: Choose one —
// • Counter all other spells.
// • Switch each creature's power and toughness until end of turn.
// • Creatures can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REVERSE_THE_POLARITY, "Reverse the Polarity", "{1}{U}{U}").modal(vec![
        (
            vec![],
            Effect::counter_all(Some(ObjectFilter::spell().other()), None),
        ),
        (
            vec![],
            Effect::until_end_of_turn(
                Objects::Matching(ObjectFilter::creature()),
                ContinuousEffectKind::SwitchPowerToughness,
            ),
        ),
        (
            vec![],
            // Rule 611.2c doesn't apply to "can't be blocked": it covers
            // creatures that arrive later too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature(),
                restriction: Restriction::CantBeBlocked,
            })]),
        ),
    ])
}
