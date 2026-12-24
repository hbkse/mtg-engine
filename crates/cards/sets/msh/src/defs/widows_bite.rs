use crate::ids::WIDOWS_BITE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Widow's Bite: Teamwork 3 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 3 or more.)
// Choose one. If this spell was cast using teamwork, choose both instead.
// • Target creature gains deathtouch until end of turn.
// • Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WIDOWS_BITE, "Widow's Bite", "{1}{B}")
        .with_ability(Ability::teamwork(3))
        .modal(vec![
            (
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Deathtouch),
            ),
            (vec![TargetSpec::creature()], Effect::pump(0, -2, -2)),
        ])
        .choosing_with_teamwork(2)
}
