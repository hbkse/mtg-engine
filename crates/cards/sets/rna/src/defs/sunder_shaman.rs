use crate::helpers::*;
use crate::ids::SUNDER_SHAMAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Sunder Shaman: This creature can't be blocked by more than one creature.
// Whenever this creature deals combat damage to a player, destroy target artifact or enchantment that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNDER_SHAMAN,
        "Sunder Shaman",
        "{R}{R}{G}{G}",
        &["Giant", "Shaman"],
        5,
        5,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::MaxBlockers(1),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::object(
                artifact_or_enchantment().triggering_player_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Whenever this creature deals combat damage to a player, destroy target artifact or enchantment that player controls."),
    )
}
