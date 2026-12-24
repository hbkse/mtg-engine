use crate::helpers::*;
use crate::ids::KINETIC_AUGUR;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Kinetic Augur: Trample (This creature can deal excess combat damage to the player or planeswalker it's attacking.)
// Kinetic Augur's power is equal to the number of instant and sorcery cards in your graveyard.
// When this creature enters, discard up to two cards, then draw that many cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINETIC_AUGUR,
        "Kinetic Augur",
        "{3}{R}",
        &["Human", "Shaman"],
        0,
        4,
    )
    .star_pt(true, false)
    .with_keywords(&[Trample])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(instant_or_sorcery_in_your_graveyard()),
            toughness: Amount::Fixed(4),
        },
    ))
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Rule 701.9b: the player chooses from none to two.
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: Some(Amount::Fixed(2)),
            }
            .named("discarded"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("discarded"),
            },
        ]))
        .with_text(
            "When this creature enters, discard up to two cards, then draw that many cards.",
        ),
    )
}
