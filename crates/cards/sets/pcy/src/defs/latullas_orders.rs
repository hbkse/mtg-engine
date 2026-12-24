use crate::ids::LATULLAS_ORDERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::*;

// Latulla's Orders: Flash
// Enchant creature
// Whenever enchanted creature deals combat damage to defending player, you may destroy target artifact that player controls.
pub fn card() -> CardDefinition {
    CardDefinition::aura(LATULLAS_ORDERS, "Latulla's Orders", "{1}{R}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered(
                // Rule 508.5: the player enchanted creature is attacking, not
                // any player its damage is redirected to.
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::attached())
                        .with(EventPredicate::Combat(true))
                        .with(EventPredicate::PlayerIs(PlayerRef::DefendingPlayer)),
                ),
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .triggering_player_controls(),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                },
            )
            .with_text("Whenever enchanted creature deals combat damage to defending player, you may destroy target artifact that player controls."),
        )
}
