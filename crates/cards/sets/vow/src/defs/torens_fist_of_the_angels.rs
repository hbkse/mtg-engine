use crate::helpers::token;
use crate::ids::TORENS_FIST_OF_THE_ANGELS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Torens, Fist of the Angels: Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
// Whenever you cast a creature spell, create a 1/1 green and white Human Soldier creature token with training.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TORENS_FIST_OF_THE_ANGELS, "Torens, Fist of the Angels", "{1}{G}{W}", &["Human", "Cleric"], 2, 2).legendary()
        .with_ability(Ability::training())
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Creature)),
                vec![],
                Effect::create_tokens(
                    token("vow", token_ids::HUMAN_SOLDIER_1_1_WHITE_GREEN),
                    1,
                ),
            )
            .with_text("Whenever you cast a creature spell, create a 1/1 green and white Human Soldier creature token with training."),
        )
}
