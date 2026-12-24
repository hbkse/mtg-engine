use crate::helpers::*;
use crate::ids::LAY_DOWN_ARMS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lay Down Arms: Exile target creature with mana value less than or equal to the number of Plains you control. Its controller gains 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LAY_DOWN_ARMS, "Lay Down Arms", "{W}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().max_mana_value_amount(count(
                ObjectFilter::permanent().subtype("Plains").you_control(),
            )),
        )],
        Effect::seq(vec![
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: false,
            },
            Effect::GainLife {
                player: PlayerRef::ControllerOfTarget(0),
                amount: Amount::Fixed(3),
            },
        ]),
    )
}
