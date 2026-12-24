use crate::helpers::*;
use crate::ids::SONG_OF_STUPEFACTION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Song of Stupefaction: Enchant creature or Vehicle
// When this Aura enters, you may mill two cards. (You may put the top two cards of your library into your graveyard.)
// Fathomless descent — Enchanted permanent gets -X/-0, where X is the number of permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SONG_OF_STUPEFACTION,
        "Song of Stupefaction",
        "{1}{U}",
        creature_or_vehicle(),
    )
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            }),
        })
        .with_text("When this Aura enters, you may mill two cards."),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached(),
        power: Amount::Scaled(
            Box::new(count(permanent_card(FilterZone::Graveyard).you_control())),
            -1,
        ),
        toughness: Amount::Fixed(0),
    }))
}
