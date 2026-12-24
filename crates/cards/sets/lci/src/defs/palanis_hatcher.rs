use crate::helpers::*;
use crate::ids::PALANIS_HATCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Palani's Hatcher: Other Dinosaurs you control have haste.
// When this creature enters, create two 0/1 green Dinosaur Egg creature tokens.
// At the beginning of combat on your turn, if you control one or more Eggs, sacrifice an Egg, then create a 3/3 green Dinosaur creature token.
pub fn card() -> CardDefinition {
    let eggs = || ObjectFilter::permanent().subtype("Egg").you_control();
    let dinosaur = || token("lci", token_ids::DINOSAUR_3_3_GREEN);
    CardDefinition::creature(
        PALANIS_HATCHER,
        "Palani's Hatcher",
        "{3}{R}{G}",
        &["Dinosaur"],
        5,
        3,
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent()
            .subtype("Dinosaur")
            .you_control()
            .other(),
        Keyword::Haste,
    ))
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            token("lci", token_ids::DINOSAUR_EGG),
            Amount::Fixed(2),
        ))
        .with_text("When this creature enters, create two 0/1 green Dinosaur Egg creature tokens."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            you_control_one(eggs()),
            vec![],
            Effect::seq(vec![
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: eggs(),
                    count: Amount::Fixed(1),
                },
                Effect::create_tokens(dinosaur(), 1),
            ]),
        )
        .with_text("At the beginning of combat on your turn, if you control one or more Eggs, sacrifice an Egg, then create a 3/3 green Dinosaur creature token."),
    )
}
