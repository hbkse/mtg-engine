use crate::helpers::*;
use crate::ids::VARRAGOTH_BLOODSKY_SIRE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Varragoth, Bloodsky Sire: Deathtouch
// Boast — {1}{B}: Target player searches their library for a card, then shuffles and puts that card on top. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VARRAGOTH_BLOODSKY_SIRE,
        "Varragoth, Bloodsky Sire",
        "{2}{B}",
        &["Demon", "Rogue"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::boast(
            vec![mana("{1}{B}")],
            vec![TargetSpec::player()],
            Effect::ForEachPlayer {
                players: PlayerRef::Target(0),
                effect: Box::new(Effect::Search {
                    filter: ObjectFilter::card_in_library(),
                    max: Amount::Fixed(1),
                    together: vec![],
                    destination: CardDestination::TopOfLibrary,
                    shuffle: true,
                }),
            },
        )
        .with_text("Boast — {1}{B}: Target player searches their library for a card, then shuffles and puts that card on top."),
    )
}
