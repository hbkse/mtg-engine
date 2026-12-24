use crate::ids::TIMELY_INTERFERENCE;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Timely Interference: Kicker {1}{R} (You may pay an additional {1}{R} as you cast this spell.)
// Target creature gets -1/-0 until end of turn. If this spell was kicked, that creature blocks this turn if able.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(TIMELY_INTERFERENCE, "Timely Interference", "{U}")
        .with_ability(Ability::kicker("{1}{R}"))
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::pump(0, -1, 0),
                Effect::when(
                    Condition::Kicked,
                    // Rule 509.1c: a requirement for this turn's declaration.
                    Effect::restrict(Objects::Target(0), Restriction::BlocksIfAble),
                ),
                Effect::draw(1),
            ]),
        )
}
