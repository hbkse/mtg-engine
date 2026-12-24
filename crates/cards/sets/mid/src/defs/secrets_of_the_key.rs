use crate::ids::SECRETS_OF_THE_KEY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Secrets of the Key: Investigate. If this spell was cast from a graveyard, investigate twice instead. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Flashback {3}{U}
pub fn card() -> CardDefinition {
    CardDefinition::instant(SECRETS_OF_THE_KEY, "Secrets of the Key", "{U}")
        .with_ability(Ability::flashback("{3}{U}"))
        .spell(
            vec![],
            Effect::if_else(
                Condition::CastFromGraveyard,
                Effect::seq(vec![Effect::investigate(), Effect::investigate()]),
                Effect::investigate(),
            ),
        )
}
