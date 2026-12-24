use crate::helpers::*;
use crate::ids::DOG_WALKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Dog Walker: Vigilance
// Disguise {R/W}{R/W} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, create two tapped 1/1 white Dog creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DOG_WALKER, "Dog Walker", "{R}{W}", &["Human", "Citizen"], 3, 1)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(Ability::disguise("{R/W}{R/W}"))
        .with_ability(
            Ability::triggered(
                Trigger::turned_face_up(),
                vec![],
                Effect::create_tokens(token("mkm", token_ids::DOG_1_1_WHITE), 2).tokens_tapped(),
            )
            .with_text("When this creature is turned face up, create two tapped 1/1 white Dog creature tokens."),
        )
}
