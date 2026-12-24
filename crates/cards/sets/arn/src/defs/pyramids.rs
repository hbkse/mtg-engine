use crate::helpers::*;
use crate::ids::PYRAMIDS;
use mtg_engine_core::ability::{
    Ability, ActivatedAbility, Instead, ProposedEvent, SpellMode, StaticAbility,
};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pyramids: {2}: Choose one —
// • Destroy target Aura attached to a land.
// • The next time target land would be destroyed this turn, remove all damage marked on it instead.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PYRAMIDS, "Pyramids", "{6}").with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .subtype("Aura")
                            .attached_to(ObjectFilter::permanent().with_type(CardType::Land)),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                SpellMode::new(
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Land),
                    )],
                    Effect::rule_about(Objects::Target(0), |land| StaticAbility::Replace {
                        event: ProposedEvent::Destroyed { what: land },
                        instead: Instead::NextTimeOnly(Box::new(Instead::Effect(Box::new(
                            Effect::RemoveMarkedDamage(Objects::Triggering),
                        )))),
                    }),
                ),
            ],
            ..ActivatedAbility::new(vec![mana("{2}")], vec![], Effect::seq(vec![]))
        })
        .with_text("{2}: Choose one —"),
    )
}
