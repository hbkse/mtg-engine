use crate::helpers::*;
use crate::ids::BIGHORNER_RANCHER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Bighorner Rancher: Vigilance
// {T}: Add an amount of {G} equal to the greatest power among creatures you control.
// Sacrifice this creature: You gain life equal to the greatest toughness among other creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BIGHORNER_RANCHER, "Bighorner Rancher", "{4}{G}", &["Human", "Ranger"], 2, 5)
        .with_keywords(&[Keyword::Vigilance])
        // Rule 605.1a: a mana ability.
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: vec![ManaType::Green],
                count: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestPower,
                },
            }),
        ))
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control().other()),
                        what: Aggregate::GreatestToughness,
                    },
                },
            )
            .with_text("Sacrifice this creature: You gain life equal to the greatest toughness among other creatures you control."),
        )
}
