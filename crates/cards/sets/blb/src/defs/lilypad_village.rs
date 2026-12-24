use crate::helpers::*;
use crate::ids::LILYPAD_VILLAGE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::ObjectFilter;

// Lilypad Village: {T}: Add {C}.
// {T}: Add {U}. Spend this mana only to cast a creature spell.
// {U}, {T}: Surveil 2. Activate only if a Bird, Frog, Otter, or Rat entered the battlefield under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(LILYPAD_VILLAGE, "Lilypad Village")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Blue]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Creature)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::happened_this_turn(
                    // Rule 110.2: under your control as it entered.
                    EventFilter::enters(
                        ObjectFilter::permanent()
                            .subtype("Bird")
                            .subtype("Frog")
                            .subtype("Otter")
                            .subtype("Rat"),
                    )
                    .by(Who::You),
                )),
                ..ActivatedAbility::new(vec![mana("{U}"), Cost::Tap], vec![], Effect::surveil(2))
            })
            .with_text("{U}, {T}: Surveil 2. Activate only if a Bird, Frog, Otter, or Rat entered the battlefield under your control this turn."),
        )
}
