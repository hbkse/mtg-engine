use crate::helpers::*;
use crate::ids::ACERERAK_THE_ARCHLICH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::mechanics::dungeon::TOMB_OF_ANNIHILATION;
use mtg_engine_core::target::ObjectFilter;

// Acererak the Archlich: When Acererak enters, if you haven't completed Tomb of Annihilation, return Acererak to its owner's hand and venture into the dungeon.
// Whenever Acererak attacks, for each opponent, you create a 2/2 black Zombie creature token unless that player sacrifices a creature of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ACERERAK_THE_ARCHLICH,
        "Acererak the Archlich",
        "{2}{B}",
        &["Zombie", "Wizard"],
        5,
        5,
    )
    .legendary()
    // Rules 603.4, 309.7: if Acererak already left, only the venture happens.
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Not(Box::new(Condition::completed_dungeon(Some(
                TOMB_OF_ANNIHILATION,
            )))),
            vec![],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Matching(ObjectFilter::attached_self())),
                Effect::venture(),
            ]),
        )
        .with_text("When Acererak enters, if you haven't completed Tomb of Annihilation, return Acererak to its owner's hand and venture into the dungeon."),
    )
    // Rule 118.12a.
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature(),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::create_tokens(
                        token("afr", token_ids::ZOMBIE_2_2_BLACK),
                        1,
                    ))),
                }),
            },
        )
        .with_text("Whenever Acererak attacks, for each opponent, you create a 2/2 black Zombie creature token unless that player sacrifices a creature of their choice."),
    )
}
