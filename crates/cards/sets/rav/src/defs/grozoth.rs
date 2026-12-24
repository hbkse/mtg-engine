use crate::helpers::*;
use crate::ids::GROZOTH;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Grozoth: Defender (This creature can't attack.)
// When this creature enters, you may search your library for any number of cards that have mana value 9, reveal them, put them into your hand, then shuffle.
// {4}: This creature loses defender until end of turn.
// Transmute {1}{U}{U} ({1}{U}{U}, Discard this card: Search your library for a card with the same mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GROZOTH, "Grozoth", "{6}{U}{U}{U}", &["Leviathan"], 9, 9)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::search_library(
                    ObjectFilter::card_in_library().mana_value(9),
                    u32::MAX,
                    CardDestination::Hand,
                )),
            })
            .with_text("When this creature enters, you may search your library for any number of cards that have mana value 9, reveal them, put them into your hand, then shuffle."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Defender],
                        ..Default::default()
                    }),
                ),
            )
            .with_text("{4}: This creature loses defender until end of turn."),
        )
        .with_ability(Ability::transmute("{1}{U}{U}"))
}
