use crate::ids::WORLDSLAYER;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Worldslayer: Whenever equipped creature deals combat damage to a player, destroy all permanents other than this Equipment.
// Equip {5} ({5}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(WORLDSLAYER, "Worldslayer", "{5}", "{5}").with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::permanent().other())),
        )
        .with_text("Whenever equipped creature deals combat damage to a player, destroy all permanents other than this Equipment."),
    )
}
