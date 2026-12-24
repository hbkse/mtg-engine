use crate::ids::RUSTMOUTH_OGRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Rustmouth Ogre: Whenever this creature deals combat damage to a player, you may destroy target artifact that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUSTMOUTH_OGRE, "Rustmouth Ogre", "{4}{R}{R}", &["Ogre"], 5, 4)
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
