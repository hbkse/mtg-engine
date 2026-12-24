use crate::helpers::*;
use crate::ids::EMERGENT_HAUNTING;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Emergent Haunting: At the beginning of your end step, if you haven't cast a spell from your hand this turn and this enchantment isn't a creature, it becomes a 3/3 Spirit creature with flying in addition to its other types.
// {2}{U}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EMERGENT_HAUNTING, "Emergent Haunting", "{1}{U}")
        .with_ability(
            // Rule 603.4: an intervening "if".
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::You),
                Condition::All(vec![
                    no_spell_from_hand_this_turn(),
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature(),
                    })),
                ]),
                vec![],
                // Rules 205.1b, 611.2a: with no duration stated it lasts as
                // long as the permanent stays.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_types: vec![CardType::Creature],
                        add_subtypes: strings(&["Spirit"]),
                        set_base_pt: Some((3, 3)),
                        add_abilities: vec![Ability::Keyword(Flying)],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            )
            .with_text("At the beginning of your end step, if you haven't cast a spell from your hand this turn and this enchantment isn't a creature, it becomes a 3/3 Spirit creature with flying in addition to its other types."),
        )
        .with_ability(
            Ability::activated(vec![mana("{2}{U}")], vec![], Effect::surveil(1))
                .with_text("{2}{U}: Surveil 1."),
        )
}
