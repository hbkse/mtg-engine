use crate::helpers::*;
use crate::ids::BANSHEE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Banshee: {X}, {T}: This creature deals half X damage, rounded down, to any target, and half X damage, rounded up, to you.
pub fn card() -> CardDefinition {
    let half = |round_up| Amount::Half {
        of: Box::new(Amount::X),
        round_up,
    };
    CardDefinition::creature(BANSHEE, "Banshee", "{2}{B}{B}", &["Spirit"], 0, 1).with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![TargetSpec::any_target()],
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), half(false)),
                    (DamageTo::Players(PlayerRef::Controller), half(true)),
                ],
            ),
        )
        .with_text("{X}, {T}: This creature deals half X damage, rounded down, to any target, and half X damage, rounded up, to you."),
    )
}
