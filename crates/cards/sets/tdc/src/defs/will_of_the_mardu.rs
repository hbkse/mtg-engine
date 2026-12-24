use crate::helpers::*;
use crate::ids::WILL_OF_THE_MARDU;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Will of the Mardu: Choose one. If you control a commander as you cast this spell, you may choose both instead.
// • Create a number of 1/1 red Warrior creature tokens equal to the number of creatures target player controls.
// • Will of the Mardu deals damage to target creature equal to the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WILL_OF_THE_MARDU, "Will of the Mardu", "{2}{W}")
        .modal(vec![
            (
                vec![TargetSpec::player()],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("tdm", token_ids::WARRIOR_1_1_RED),
                    count(ObjectFilter::creature().controlled_by_target(0)),
                ),
            ),
            (
                vec![TargetSpec::creature()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: count(creatures_you_control()),
                },
            ),
        ])
        // Rules 700.2d / 601.2b, judged as the modes are chosen.
        .choosing_more_if(you_control_a_commander(), 1, 2)
}
