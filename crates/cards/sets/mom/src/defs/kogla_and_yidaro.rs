use crate::helpers::*;
use crate::ids::KOGLA_AND_YIDARO;
use mtg_engine_core::ability::{
    Ability, Cost,
    Keyword::{Haste, Trample},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::target::TargetSpec;

// Kogla and Yidaro: When Kogla and Yidaro enters, choose one —
// • It gains trample and haste until end of turn.
// • It fights target creature you don't control.
// {2}{R}{G}, Discard this card: Destroy up to one target artifact or enchantment. Shuffle this card into your library from your graveyard, then draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOGLA_AND_YIDARO,
        "Kogla and Yidaro",
        "{2}{R}{R}{G}{G}",
        &["Ape", "Dinosaur", "Turtle"],
        7,
        7,
    )
    .legendary()
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::gain_keyword(Objects::This, Trample),
                        Effect::gain_keyword(Objects::This, Haste),
                    ]),
                ),
                (
                    vec![TargetSpec::creature().opponent_controls()],
                    Effect::Fight {
                        a: Objects::This,
                        b: Objects::Target(0),
                    },
                ),
            ],
            false,
        )
        .with_text("When Kogla and Yidaro enters, choose one —\n• It gains trample and haste until end of turn.\n• It fights target creature you don't control."),
    )
    .with_ability(
        // Rule 113.6: it works from the hand; "this card" follows it to the
        // graveyard (400.7).
        Ability::activated(
            vec![mana("{2}{R}{G}"), Cost::DiscardThis],
            vec![TargetSpec::object(artifact_or_enchantment()).optional()],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::PutIntoLibrary {
                    what: Objects::This,
                    position: LibraryPosition::Shuffled,
                },
                Effect::draw(1),
            ]),
        )
        .with_text("{2}{R}{G}, Discard this card: Destroy up to one target artifact or enchantment. Shuffle this card into your library from your graveyard, then draw a card."),
    )
}
