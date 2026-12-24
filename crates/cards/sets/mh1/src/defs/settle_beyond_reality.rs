use crate::helpers::*;
use crate::ids::SETTLE_BEYOND_REALITY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Settle Beyond Reality: Choose one or both —
// • Exile target creature you don't control.
// • Exile target creature you control, then return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SETTLE_BEYOND_REALITY, "Settle Beyond Reality", "{4}{W}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::object(opponents_creature())],
                    Effect::exile(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::object(creatures_you_control())],
                    Effect::seq(vec![
                        Effect::exile(Objects::Target(0)).named("exiled"),
                        return_under_owners_control(Objects::named("exiled")),
                    ]),
                ),
            ],
        )
        .choosing_at_least(1)
}
