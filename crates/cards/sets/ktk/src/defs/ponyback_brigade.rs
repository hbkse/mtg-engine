use crate::helpers::*;
use crate::ids::PONYBACK_BRIGADE;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
// Ponyback Brigade: When this creature enters or is turned face up, create three 1/1 red Goblin creature tokens.
// Morph {2}{R}{W}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its morph cost.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PONYBACK_BRIGADE, "Ponyback Brigade", "{3}{R}{W}{B}", &["Goblin", "Warrior"], 2, 2)
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::turned_face_up()]),
            vec![],
            Effect::create_tokens(token("ktk", token_ids::GOBLIN_1_1_RED), 3),
        )
        .with_text("When this creature enters or is turned face up, create three 1/1 red Goblin creature tokens."),
    )
    .with_ability(Ability::morph("{2}{R}{W}{B}"))
}
