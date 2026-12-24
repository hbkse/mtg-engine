use crate::helpers::*;
use crate::ids::STINGING_LICID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Stinging Licid: {1}{U}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {U} to end this effect.
// Whenever enchanted creature becomes tapped, this creature deals 2 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STINGING_LICID, "Stinging Licid", "{1}{U}", &["Licid"], 1, 1)
        .with_ability(licid("{1}{U}", "{U}"))
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::attached()),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                    amount: Amount::Fixed(2),
                },
            )
            .with_text("Whenever enchanted creature becomes tapped, this creature deals 2 damage to that creature's controller."),
        )
}
