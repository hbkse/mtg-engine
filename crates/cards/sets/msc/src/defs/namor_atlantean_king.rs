use crate::helpers::*;
use crate::ids::NAMOR_ATLANTEAN_KING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Namor, Atlantean King: Flying
// Whenever you cast a noncreature spell, create a 1/1 blue Merfolk creature token.
// Whenever Namor attacks a player who has more life than you, other creatures you control attacking that player get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAMOR_ATLANTEAN_KING,
        "Namor, Atlantean King",
        "{1}{W}{U}",
        &["Mutant", "Merfolk", "Noble"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::create_tokens(token("msc", token_ids::MERFOLK_1_1_BLUE), 1),
        )
        .with_text("Whenever you cast a noncreature spell, create a 1/1 blue Merfolk creature token."),
    )
    .with_ability(
        // Not an "if" (rule 603.4): who has more life matters only as he
        // attacks.
        Ability::triggered(
            Trigger::While {
                trigger: Box::new(Trigger::attacks(
                    ObjectFilter::attached_self().attacking_player(ControllerFilter::Opponent),
                )),
                condition: Condition::AmountAtLeast {
                    amount: Amount::Minus(
                        Box::new(Amount::LifeOf(PlayerRef::DefendingPlayer)),
                        Box::new(Amount::LifeOf(PlayerRef::Controller)),
                    ),
                    n: 1,
                },
            },
            vec![],
            Effect::Pump {
                what: Objects::Matching(
                    creatures_you_control()
                        .other()
                        .attacking_player(ControllerFilter::DefendingPlayer),
                ),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("Whenever Namor attacks a player who has more life than you, other creatures you control attacking that player get +2/+0 until end of turn."),
    )
}
