use crate::helpers::*;
use crate::ids::SUSURIAN_VOIDBORN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Susurian Voidborn: Whenever this creature or another creature or artifact you control dies, target opponent loses 1 life and you gain 1 life.
// Warp {B} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUSURIAN_VOIDBORN,
        "Susurian Voidborn",
        "{2}{B}",
        &["Vampire", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                artifact_or_creature(),
            ])),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(1),
                },
                Effect::gain_life(1),
            ]),
        )
        .with_text("Whenever this creature or another creature or artifact you control dies, target opponent loses 1 life and you gain 1 life."),
    )
    .with_ability(Ability::warp("{B}"))
}
