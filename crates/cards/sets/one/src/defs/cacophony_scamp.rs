use crate::ids::CACOPHONY_SCAMP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cacophony Scamp: Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
// When this creature dies, it deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CACOPHONY_SCAMP,
        "Cacophony Scamp",
        "{R}",
        &["Phyrexian", "Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::attached_self(),
                },
                then: Some(Box::new(Effect::Proliferate)),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, proliferate."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                // Its power as it last existed (rule 603.10a).
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature dies, it deals damage equal to its power to any target."),
    )
}
