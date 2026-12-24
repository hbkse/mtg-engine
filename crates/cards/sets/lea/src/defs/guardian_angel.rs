use crate::ids::GUARDIAN_ANGEL;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Guardian Angel: Prevent the next X damage that would be dealt to any target this turn. Until end of turn, you may pay {1} any time you could cast an instant. If you do, prevent the next 1 damage that would be dealt to that permanent or player this turn.
// Rule 116.2c: paying {1} later is a special action.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GUARDIAN_ANGEL, "Guardian Angel", "{X}{W}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::prevent_next_damage_to_target(0, mtg_engine_core::effect::Amount::X),
            Effect::GrantSpecialAction {
                cost: mtg_engine_core::mana::ManaCost::parse("{1}").unwrap(),
                effect: Box::new(Effect::prevent_next_damage_to_target(
                    0,
                    mtg_engine_core::effect::Amount::Fixed(1),
                )),
            },
        ]),
    )
}
