use crate::helpers::*;
use crate::ids::BRAMBLE_WURM;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bramble Wurm: Reach, trample
// When this creature enters, you gain 5 life.
// {2}{G}, Exile this card from your graveyard: You gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRAMBLE_WURM, "Bramble Wurm", "{6}{G}", &["Wurm"], 7, 6)
        .with_keywords(&[Keyword::Reach, Keyword::Trample])
        .with_ability(
            Ability::when_enters(Effect::gain_life(5))
                .with_text("When this creature enters, you gain 5 life."),
        )
        .with_ability(graveyard_ability(
            vec![mana("{2}{G}"), Cost::ExileThis],
            Effect::gain_life(5),
            None,
            "{2}{G}, Exile this card from your graveyard: You gain 5 life.",
        ))
}
