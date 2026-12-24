use crate::helpers::*;
use crate::ids::THE_PRIMA_VISTA;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;

// The Prima Vista: Flying
// Whenever you cast a noncreature spell, if at least four mana was spent to cast it, The Prima Vista becomes an artifact creature until end of turn.
// Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_PRIMA_VISTA, "The Prima Vista", "{4}{U}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered_if(
                Trigger::casts(Who::You, noncreature_spell()),
                Condition::AmountAtLeast {
                    amount: mana_spent_on(Objects::Triggering),
                    n: 4,
                },
                vec![],
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
            )
            .with_text("Whenever you cast a noncreature spell, if at least four mana was spent to cast it, The Prima Vista becomes an artifact creature until end of turn."),
        )
        .with_ability(Ability::crew(2))
}
