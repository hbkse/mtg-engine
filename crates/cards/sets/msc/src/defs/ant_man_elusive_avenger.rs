use crate::helpers::*;
use crate::ids::ANT_MAN_ELUSIVE_AVENGER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Ant-Man, Elusive Avenger: Ant-Man can't be blocked by creatures with greater power.
// Whenever Ant-Man deals combat damage to a player, create that many Treasure tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANT_MAN_ELUSIVE_AVENGER,
        "Ant-Man, Elusive Avenger",
        "{1}{U}{R}",
        &["Human", "Rogue", "Hero"],
        1,
        2,
    )
    .legendary()
    // Rule 608.2h: "greater power" than Ant-Man's as it's checked.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().min_power_amount(
            Amount::Plus(
                Box::new(Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                }),
                1,
            ),
        )),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("msc", token_ids::TREASURE),
                Amount::EventAmount,
            ),
        )
        .with_text(
            "Whenever Ant-Man deals combat damage to a player, create that many Treasure tokens.",
        ),
    )
}
