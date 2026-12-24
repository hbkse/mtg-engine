use crate::helpers::*;
use crate::ids::HAZEZON_TAMAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Hazezon Tamar: When Hazezon enters, create X 1/1 Sand Warrior creature tokens that are red, green, and white at the beginning of your next upkeep, where X is the number of lands you control at that time.
// When Hazezon leaves the battlefield, exile all Sand Warriors.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAZEZON_TAMAR,
        "Hazezon Tamar",
        "{4}{R}{G}{W}",
        &["Human", "Warrior"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::delayed(
                DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("dmu", token_ids::SAND_WARRIOR),
                    count(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                ),
            ),
        )
        .with_text("When Hazezon enters, create X 1/1 Sand Warrior creature tokens that are red, green, and white at the beginning of your next upkeep, where X is the number of lands you control at that time."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::exile(Objects::Matching(
                ObjectFilter::permanent()
                    .subtype("Sand")
                    .with(Predicate::Subtype(vec!["Warrior".into()])),
            )),
        )
        .with_text("When Hazezon leaves the battlefield, exile all Sand Warriors."),
    )
}
