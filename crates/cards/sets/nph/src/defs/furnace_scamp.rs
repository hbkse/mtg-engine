use crate::ids::FURNACE_SCAMP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Furnace Scamp: Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, this creature deals 3 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURNACE_SCAMP,
        "Furnace Scamp",
        "{R}",
        &["Phyrexian", "Beast"],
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
                // Rule 608.2h: the sacrificed creature is the source, as it
                // last existed.
                then: Some(Box::new(Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(3),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, this creature deals 3 damage to that player."),
    )
}
