use crate::helpers::*;
use crate::ids::EYES_OF_THE_WISENT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Eyes of the Wisent: Whenever an opponent casts a blue spell during your turn, you may create a 4/4 green Elemental creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(EYES_OF_THE_WISENT, "Eyes of the Wisent", "{1}{G}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elemental"])
        .with_ability(
            Ability::triggered_if(
                Trigger::casts(Who::Opponent, ObjectFilter::spell().color(Color::Blue)),
                Condition::YourTurn,
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::create_tokens(
                        token("lrw", token_ids::ELEMENTAL_4_4_GREEN),
                        1,
                    )),
                },
            )
            .with_text("Whenever an opponent casts a blue spell during your turn, you may create a 4/4 green Elemental creature token."),
        )
}
