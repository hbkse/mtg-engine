use crate::helpers::*;
use crate::ids::H_E_R_B_I_E_LOVABLE_ROBOT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, ManaProduce};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::turn::Step;

// H.E.R.B.I.E., Lovable Robot: Flying
// At the beginning of combat on your turn, if you've cast a noncreature spell this turn, surveil 1.
// {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        H_E_R_B_I_E_LOVABLE_ROBOT,
        "H.E.R.B.I.E., Lovable Robot",
        "{2}",
        &["Robot", "Scout"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            Condition::happened_this_turn(EventFilter::cast(Who::You, noncreature_spell())),
            vec![],
            Effect::surveil(1),
        )
        .with_text("At the beginning of combat on your turn, if you've cast a noncreature spell this turn, surveil 1."),
    )
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(mana_ability(
        vec![mana("{1}"), Cost::Tap],
        Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }),
    ))
}
