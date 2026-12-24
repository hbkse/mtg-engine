use crate::helpers::*;
use crate::ids::BEACON_HAWK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Beacon Hawk: Flying
// Whenever this creature deals combat damage to a player, you may untap target creature.
// {W}: This creature gets +0/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BEACON_HAWK, "Beacon Hawk", "{1}{W}", &["Bird"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::Untap(Objects::Target(0))),
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, you may untap target creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{W}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(0),
                    toughness: Amount::Fixed(1),
                },
            )
            .with_text("{W}: This creature gets +0/+1 until end of turn."),
        )
}
