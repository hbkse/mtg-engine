use crate::ids::SOLTARI_VISIONARY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Soltari Visionary: Shadow (This creature can block or be blocked by only creatures with shadow.)
// Whenever this creature deals damage to a player, destroy target enchantment that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLTARI_VISIONARY,
        "Soltari Visionary",
        "{1}{W}{W}",
        &["Soltari", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached_self(),
                None,
                DamageRecipient::Player(Who::Any),
            ),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .triggering_player_controls(),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Whenever this creature deals damage to a player, destroy target enchantment that player controls."),
    )
}
