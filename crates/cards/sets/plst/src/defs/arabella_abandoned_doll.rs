use crate::helpers::*;
use crate::ids::ARABELLA_ABANDONED_DOLL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageTo, Effect, Objects, PlayerRef};

// Arabella, Abandoned Doll: Whenever Arabella attacks, it deals X damage to each opponent and you gain X life, where X is the number of creatures you control with power 2 or less.
pub fn card() -> CardDefinition {
    let x = count(creatures_you_control().max_power(2));
    CardDefinition::creature(
        ARABELLA_ABANDONED_DOLL,
        "Arabella, Abandoned Doll",
        "{R}{W}",
        &["Toy"],
        1,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::EachOpponent),
                    amount: x.clone(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: x,
                },
            ]),
        )
        .with_text("Whenever Arabella attacks, it deals X damage to each opponent and you gain X life, where X is the number of creatures you control with power 2 or less."),
    )
}
