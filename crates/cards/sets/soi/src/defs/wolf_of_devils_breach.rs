use crate::ids::WOLF_OF_DEVILS_BREACH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::TargetSpec;

// Wolf of Devil's Breach: Whenever this creature attacks, you may pay {1}{R} and discard a card. If you do, this creature deals damage to target creature or planeswalker equal to the discarded card's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOLF_OF_DEVILS_BREACH,
        "Wolf of Devil's Breach",
        "{3}{R}{R}",
        &["Elemental", "Wolf"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature_or_planeswalker()],
            // Rules 118.12 / 608.2c: the card the cost discarded is the
            // one it last moved.
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::All(vec![
                    ResolutionCost::Mana {
                        mana: ManaCost::parse("{1}{R}").unwrap(),
                        life: 0,
                    },
                    ResolutionCost::Discard { count: 1 },
                ]),
                then: Some(Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::named("paid"),
                        what: Quantity::ManaValue,
                    },
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature attacks, you may pay {1}{R} and discard a card. If you do, this creature deals damage to target creature or planeswalker equal to the discarded card's mana value."),
    )
}
