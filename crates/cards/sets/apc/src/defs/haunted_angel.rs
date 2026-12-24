use crate::ids::HAUNTED_ANGEL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;

// Haunted Angel: Flying
// When this creature dies, exile it and each other player creates a 3/3 black Angel creature token with flying.
pub fn card() -> CardDefinition {
    // No Scryfall token set prints it.
    let angel = CardDefinition::creature_token("Angel", &[Color::Black], &["Angel"], 3, 3)
        .with_keywords(&[Keyword::Flying]);
    CardDefinition::creature(HAUNTED_ANGEL, "Haunted Angel", "{2}{W}", &["Angel"], 3, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This),
                    Effect::create_tokens_for(PlayerRef::EachOpponent, angel, Amount::Fixed(1)),
                ]),
            )
            .with_text("When this creature dies, exile it and each other player creates a 3/3 black Angel creature token with flying."),
        )
}
