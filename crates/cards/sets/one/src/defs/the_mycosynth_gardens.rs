use crate::helpers::*;
use crate::ids::THE_MYCOSYNTH_GARDENS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Mycosynth Gardens: {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
// {X}, {T}: This land becomes a copy of target nontoken artifact you control with mana value X.
pub fn card() -> CardDefinition {
    CardDefinition::land(THE_MYCOSYNTH_GARDENS, "The Mycosynth Gardens")
        .with_subtypes(&["Sphere"])
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{X}"), Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .token(false)
                        .mana_value_amount(Amount::X),
                )],
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::Target(0),
                    except: Default::default(),
                    keep_this_ability: false,
                    until_end_of_turn: false,
                },
            )
            .with_text("{X}, {T}: This land becomes a copy of target nontoken artifact you control with mana value X."),
        )
}
