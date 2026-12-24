use crate::helpers::*;
use crate::ids::MENTORS_GUIDANCE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mentor's Guidance: When you cast this spell, copy it if you control a planeswalker, Cleric, Druid, Shaman, Warlock, or Wizard.
// Scry 1, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MENTORS_GUIDANCE, "Mentor's Guidance", "{2}{U}")
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast_this_spell(),
                you_control_one(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::permanent().with_type(CardType::Planeswalker),
                    ObjectFilter::permanent().subtype("Cleric"),
                    ObjectFilter::permanent().subtype("Druid"),
                    ObjectFilter::permanent().subtype("Shaman"),
                    ObjectFilter::permanent().subtype("Warlock"),
                    ObjectFilter::permanent().subtype("Wizard"),
                ])),
                vec![],
                Effect::copy_spell(Objects::Triggering),
            )
            .with_text("When you cast this spell, copy it if you control a planeswalker, Cleric, Druid, Shaman, Warlock, or Wizard."),
        )
        .spell(vec![], Effect::seq(vec![Effect::scry(1), Effect::draw(1)]))
}
