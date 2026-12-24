use crate::helpers::*;
use crate::ids::SEANCE_BOARD;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Séance Board: Morbid — At the beginning of each end step, if a creature died this turn, put a soul counter on this artifact.
// {T}: Add X mana of any one color, where X is the number of soul counters on this artifact. Spend this mana only to cast instant, sorcery, Demon, and Spirit spells.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SEANCE_BOARD, "Séance Board", "{2}")
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::creature_died_this_turn(),
                vec![],
                put_counters(Objects::This, named("soul"), 1),
            )
            .with_text("Morbid — At the beginning of each end step, if a creature died this turn, put a soul counter on this artifact."),
        )
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(named("soul")),
                },
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().any_of(vec![
                    instant_or_sorcery_spell(),
                    ObjectFilter::spell().subtype("Demon").subtype("Spirit"),
                ])),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
}
