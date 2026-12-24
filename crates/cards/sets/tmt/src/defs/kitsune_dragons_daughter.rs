use crate::ids::KITSUNE_DRAGONS_DAUGHTER;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kitsune, Dragon's Daughter: Vigilance
// Whenever Kitsune enters or deals combat damage to a player, you may exchange control of two other target creatures controlled by different players.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITSUNE_DRAGONS_DAUGHTER,
        "Kitsune, Dragon's Daughter",
        "{4}{U}{U}",
        &["Fox", "Warlock", "Avatar"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::this_deals_combat_damage_to_player(),
            ]),
            vec![
                TargetSpec::creature().other(),
                TargetSpec::creature().other().different_controller_from(0),
            ],
            Effect::Optional {
                effect: Box::new(Effect::ExchangeControl {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                }),
            },
        )
        .with_text("Whenever Kitsune enters or deals combat damage to a player, you may exchange control of two other target creatures controlled by different players."),
    )
}
