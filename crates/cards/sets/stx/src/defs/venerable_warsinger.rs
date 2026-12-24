use crate::ids::VENERABLE_WARSINGER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Venerable Warsinger: Vigilance, trample
// Whenever this creature deals combat damage to a player, you may return target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of damage this creature dealt to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VENERABLE_WARSINGER,
        "Venerable Warsinger",
        "{1}{R}{W}",
        &["Spirit", "Cleric"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            // Rules 603.3d / 608.2h: X, the damage dealt, as the target is
            // chosen.
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .max_mana_value_amount(Amount::EventAmount),
            )],
            Effect::Optional {
                effect: Box::new(Effect::put_onto_battlefield(Objects::Target(0))),
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, you may return target creature card with mana value X or less from your graveyard to the battlefield, where X is the amount of damage this creature dealt to that player."),
    )
}
