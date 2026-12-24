use crate::helpers::*;
use crate::ids::{LORD_OF_THE_PIT, THOMIL_THE_DESTROYER};
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef, ResolutionCost};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Thomil, the Destroyer: +2: Create a 2/2 black Zombie creature token.
// 0: You may sacrifice a creature. If you do, add {B}{B}{B}.
// −5: Create a Lord of the Pit token. (It's a {4}{B}{B}{B} 7/7 Demon creature with flying, trample, and "At the beginning of your upkeep, sacrifice another creature. If you can't, this token deals 7 damage to you.")
// Thomil, the Destroyer can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        THOMIL_THE_DESTROYER,
        "Thomil, the Destroyer",
        "{3}{B}{B}",
        "Thomil",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::create_tokens(token("fdn", token_ids::ZOMBIE_2_2_BLACK), 1),
        )
        .with_text("+2: Create a 2/2 black Zombie creature token."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::creature(),
                },
                then: Some(Box::new(Effect::produce(ManaProduce::Fixed(vec![
                        ManaType::Black;
                        3
                    ])))),
                otherwise: None,
            },
        )
        .with_text("0: You may sacrifice a creature. If you do, add {B}{B}{B}."),
    )
    .with_ability(
        Ability::loyalty(
            -5,
            vec![],
            Effect::CreateNamedToken {
                player: PlayerRef::Controller,
                card: LORD_OF_THE_PIT,
                count: Amount::Fixed(1),
            },
        )
        .with_text("−5: Create a Lord of the Pit token."),
    )
}
