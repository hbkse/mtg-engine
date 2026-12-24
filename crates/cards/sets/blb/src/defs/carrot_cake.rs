use crate::helpers::*;
use crate::ids::CARROT_CAKE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Carrot Cake: When this artifact enters and when you sacrifice it, create a 1/1 white Rabbit creature token and scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// {2}, {T}, Sacrifice this artifact: You gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CARROT_CAKE, "Carrot Cake", "{1}{W}")
        .with_subtypes(&["Food"])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::this_enters(),
                    Trigger::sacrificed(ObjectFilter::attached_self()),
                ]),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("blb", token_ids::RABBIT), 1),
                    Effect::scry(1),
                ]),
            )
            .with_text("When this artifact enters and when you sacrifice it, create a 1/1 white Rabbit creature token and scry 1."),
        )
        .with_ability(food_ability("artifact"))
}
