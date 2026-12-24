use crate::helpers::*;
use crate::ids::QUICKSILVER_FOUNTAIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CharacteristicChanges;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::ForAsLongAs;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Quicksilver Fountain: At the beginning of each player's upkeep, that player puts a flood counter on target non-Island land they control of their choice. That land is an Island for as long as it has a flood counter on it.
// At the beginning of each end step, if all lands on the battlefield are Islands, remove all flood counters from them.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(QUICKSILVER_FOUNTAIN, "Quicksilver Fountain", "{3}")
.with_ability(Ability::triggered(Trigger::step_begins(Step::Upkeep, Who::Any), vec![TargetSpec::object(land().not_subtype("Island").triggering_player_controls())], Effect::seq(vec![
    Effect::performed_by(PlayerRef::Triggering, put_counters(Objects::Target(0), named("flood"), 1)),
    // Rules 305.7, 611.2b: it's an Island and nothing else.
    Effect::ForAsLongAs { condition: ForAsLongAs::Matches { what: Objects::Target(0), filter: ObjectFilter::permanent().with_counter(named("flood")) }, effect: Box::new(Effect::Continuous { what: Objects::Target(0), kind: ContinuousEffectKind::Characteristics(CharacteristicChanges { set_subtypes: Some(strings(&["Island"])), ..Default::default() }), until_end_of_turn: false }) },
])).targets_chosen_by(PlayerRef::Triggering).with_text("At the beginning of each player's upkeep, that player puts a flood counter on target non-Island land they control of their choice. That land is an Island for as long as it has a flood counter on it."))
.with_ability(Ability::triggered_if(Trigger::step_begins(Step::End, Who::Any), Condition::AmountEquals { amount: count(land().not_subtype("Island")), n: 0 }, vec![], remove_all_from_each(land(), "flood")).with_text("At the beginning of each end step, if all lands on the battlefield are Islands, remove all flood counters from them."))
}
