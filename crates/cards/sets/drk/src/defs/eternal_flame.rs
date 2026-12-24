use crate::helpers::*;
use crate::ids::ETERNAL_FLAME;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Eternal Flame: Eternal Flame deals X damage to target opponent or planeswalker and half X damage, rounded up, to you, where X is the number of Mountains you control.
pub fn card() -> CardDefinition {
    let mountains = || count(ObjectFilter::permanent().subtype("Mountain").you_control());
    CardDefinition::sorcery(ETERNAL_FLAME, "Eternal Flame", "{2}{R}{R}").spell(
        vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
            TargetFilter::Player(ControllerFilter::Opponent),
            TargetFilter::Object(planeswalker()),
        ]))],
        Effect::damage_at_once(
            Objects::This,
            vec![
                (DamageTo::Target(0), mountains()),
                (
                    DamageTo::Players(PlayerRef::Controller),
                    Amount::Half {
                        of: Box::new(mountains()),
                        round_up: true,
                    },
                ),
            ],
        ),
    )
}
