use crate::helpers::*;
use crate::ids::THE_LAST_AGNI_KAI;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Last Agni Kai: Target creature you control fights target creature an opponent controls. If the creature the opponent controls is dealt excess damage this way, add that much {R}.
// Until end of turn, you don't lose unspent red mana as steps and phases end.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THE_LAST_AGNI_KAI, "The Last Agni Kai", "{1}{R}").spell(
        vec![
            TargetSpec::object(creatures_you_control()),
            TargetSpec::object(ObjectFilter::creature().opponent_controls()),
        ],
        Effect::seq(vec![
            // The fight records the excess damage dealt to its second
            // creature (rule 120.4b).
            Effect::Fight {
                a: Objects::Target(0),
                b: Objects::Target(1),
            }
            .named("damaged"),
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Red],
                count: Amount::excess_named("damaged"),
            }),
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::KeepUnspentMana {
                mana: Some(ManaType::Red),
                who: Who::You,
            })]),
        ]),
    )
}
