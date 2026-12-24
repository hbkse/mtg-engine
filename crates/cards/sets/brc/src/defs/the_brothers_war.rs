use crate::helpers::*;
use crate::ids::THE_BROTHERS_WAR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// The Brothers' War: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create two tapped Powerstone tokens.
// II — Choose two target players. Until your next turn, each creature they control attacks the other chosen player each combat if able.
// III — This Saga deals X damage to any target and X damage to any other target, where X is the number of artifacts you control.
pub fn card() -> CardDefinition {
    let attacks_the_other = |i: usize| {
        Effect::grant_player_abilities_to(
            PlayerRef::Target(i),
            vec![Ability::Static(StaticAbility::Restriction {
                filter: creatures_you_control(),
                restriction: Restriction::AttacksPlayerIfAble(Who::Opponent),
            })],
        )
    };
    CardDefinition::saga(THE_BROTHERS_WAR, "The Brothers' War", "{3}{R}")
.with_ability(Ability::chapter(&[1], vec![], create_powerstones(2))
    .with_text("I — Create two tapped Powerstone tokens."))
.with_ability(Ability::chapter(
    &[2],
    vec![TargetSpec::player(), TargetSpec::player()],
    Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![attacks_the_other(0), attacks_the_other(1)]))),
).with_text("II — Choose two target players. Until your next turn, each creature they control attacks the other chosen player each combat if able."))
.with_ability(Ability::chapter(
    &[3],
    vec![TargetSpec::any_target(), TargetSpec::any_target()],
    Effect::damage_at_once(Objects::This, vec![
        (DamageTo::Target(0), artifacts_you_control()),
        (DamageTo::Target(1), artifacts_you_control()),
    ]),
).with_text("III — This Saga deals X damage to any target and X damage to any other target, where X is the number of artifacts you control."))
}
