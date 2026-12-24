use crate::ids::CONTEMPT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Contempt: Enchant creature
// When enchanted creature attacks, return it and this Aura to their owners' hands at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::aura(CONTEMPT, "Contempt", "{1}{U}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::delayed(
                DelayedAt::EndOfCombat,
                Effect::ReturnToHand(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::permanent().among(Objects::Triggering),
                    ObjectFilter::attached_self(),
                ]))),
            ),
        )
        .with_text("When enchanted creature attacks, return it and this Aura to their owners' hands at end of combat."),
    )
}
