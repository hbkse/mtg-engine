use crate::ids::MECHAN_SHIELDMATE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Mechan Shieldmate: Defender
// As long as an artifact entered the battlefield under your control this turn, this creature can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MECHAN_SHIELDMATE,
        "Mechan Shieldmate",
        "{1}{U}",
        &["Robot", "Soldier"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Defender])
    .with_ability(Ability::as_long_as(
        // Rule 110.2: under your control as it entered.
        Condition::happened_this_turn(
            EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Artifact))
                .by(Who::You),
        ),
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
