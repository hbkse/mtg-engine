use crate::ids::CAUSTIC_WASPS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Caustic Wasps: Flying
// Whenever this creature deals combat damage to a player, you may destroy target artifact that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CAUSTIC_WASPS, "Caustic Wasps", "{2}{G}", &["Insect"], 1, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .triggering_player_controls(),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, you may destroy target artifact that player controls."),
        )
}
