use crate::helpers::*;
use crate::ids::SPLINTERFRIGHT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Splinterfright: Trample
// Splinterfright's power and toughness are each equal to the number of creature cards in your graveyard.
// At the beginning of your upkeep, mill two cards. (Put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPLINTERFRIGHT,
        "Splinterfright",
        "{2}{G}",
        &["Elemental"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Trample])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creature_card_in_your_graveyard()),
            toughness: count(creature_card_in_your_graveyard()),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        )
        .with_text("At the beginning of your upkeep, mill two cards."),
    )
}
