use crate::ids::ORIMS_CHANT;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Orim's Chant: Kicker {W} (You may pay an additional {W} as you cast this spell.)
// Target player can't cast spells this turn. If this spell was kicked, creatures can't attack this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ORIMS_CHANT, "Orim's Chant", "{W}")
        .with_ability(Ability::kicker("{W}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::player_gets(
                    PlayerRef::Target(0),
                    StaticAbility::CantCast {
                        spells: ObjectFilter::spell(),
                        casters: Who::You,
                    },
                ),
                // Rule 611.2c: a rules change, so later arrivals too.
                Effect::when(
                    Condition::Kicked,
                    Effect::grant_player_abilities(vec![Ability::Static(
                        StaticAbility::Restriction {
                            filter: ObjectFilter::creature(),
                            restriction: Restriction::CantAttack,
                        },
                    )]),
                ),
            ]),
        )
}
