use crate::helpers::*;
use crate::ids::LEECHING_LICID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Leeching Licid: {B}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant creature. Attach it to target creature. You may pay {B} to end this effect.
// At the beginning of the upkeep of enchanted creature's controller, this creature deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::creature(LEECHING_LICID, "Leeching Licid", "{1}{B}", &["Licid"], 1, 1)
        .with_ability(licid("{B}", "{B}"))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of the upkeep of enchanted creature's controller, this creature deals 1 damage to that player."),
        )
}
