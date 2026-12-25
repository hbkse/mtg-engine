use crate::helpers::*;
use crate::ids::MAGAR_OF_THE_MAGIC_STRINGS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::TargetSpec;

// Magar of the Magic Strings: {1}{B}{R}: Note the name of target instant or sorcery card in your graveyard and put it onto the battlefield face down. It's a 3/3 creature with "Whenever this creature deals combat damage to a player, you may create a copy of the card with the noted name. You may cast the copy without paying its mana cost" and "If this creature would leave the battlefield, exile it instead of putting it anywhere else."
pub fn card() -> CardDefinition {
    CardDefinition::creature(MAGAR_OF_THE_MAGIC_STRINGS, "Magar of the Magic Strings", "{1}{B}{R}", &["Minotaur", "Performer"], 3, 3)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{R}")],
                vec![TargetSpec::object(instant_or_sorcery_in_your_graveyard())],
                // Rules 708.2 / 708.3 / 707.13.
                Effect::PutOntoBattlefieldFaceDown {
                    what: Objects::Target(0),
                    face_down: FaceDown::NotedSpell {
                        power: 3,
                        toughness: 3,
                    },
                    under: None,
                    tapped: false,
                },
            )
            .with_text("{1}{B}{R}: Note the name of target instant or sorcery card in your graveyard and put it onto the battlefield face down. It's a 3/3 creature with \"Whenever this creature deals combat damage to a player, you may create a copy of the card with the noted name. You may cast the copy without paying its mana cost\" and \"If this creature would leave the battlefield, exile it instead of putting it anywhere else.\""),
        )
}
