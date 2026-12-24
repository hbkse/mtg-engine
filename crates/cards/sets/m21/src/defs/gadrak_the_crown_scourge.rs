use crate::helpers::*;
use crate::ids::GADRAK_THE_CROWN_SCOURGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Gadrak, the Crown-Scourge: Flying
// Gadrak can't attack unless you control four or more artifacts.
// At the beginning of your end step, create a Treasure token for each nontoken creature that died this turn. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GADRAK_THE_CROWN_SCOURGE,
        "Gadrak, the Crown-Scourge",
        "{2}{R}",
        &["Dragon"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    // Rule 508.1c: "can't attack unless ..." is a restriction while the
    // condition doesn't hold.
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(control_at_least(
            ObjectFilter::permanent().with_type(CardType::Artifact),
            4,
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            // Rule 700.4: "died" is put into a graveyard from the battlefield.
            Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("m21", token_ids::TREASURE)),
                count: Amount::count_this_turn(EventFilter::dies(
                    ObjectFilter::creature().token(false),
                )),
                tapped: false,
                counters: vec![],
                attached_to: None,
            },
        )
        .with_text("At the beginning of your end step, create a Treasure token for each nontoken creature that died this turn."),
    )
}
