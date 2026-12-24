use crate::helpers::*;
use crate::ids::MYTHOS_OF_VADROK;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Mythos of Vadrok: Mythos of Vadrok deals 5 damage divided as you choose among any number of target creatures and/or planeswalkers. If {W}{U} was spent to cast this spell, until your next turn, those permanents can't attack or block and their activated abilities can't be activated.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MYTHOS_OF_VADROK, "Mythos of Vadrok", "{2}{R}{R}").spell(
        vec![TargetSpec::object(creature_or_planeswalker()).divided(5)],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
            Effect::when(
                spent_both(ManaType::White, ManaType::Blue),
                Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                    Effect::restrict(Objects::EachTarget, Restriction::CantAttackOrBlock),
                    Effect::restrict(
                        Objects::EachTarget,
                        Restriction::abilities_cant_be_activated(),
                    ),
                ]))),
            ),
        ]),
    )
}
