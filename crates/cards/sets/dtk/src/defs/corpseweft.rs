use crate::helpers::*;
use crate::ids::CORPSEWEFT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Corpseweft: {1}{B}, Exile one or more creature cards from your graveyard: Create a tapped X/X black Zombie Horror creature token, where X is twice the number of cards exiled this way.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CORPSEWEFT, "Corpseweft", "{2}{B}").with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::ExileAnyNumber {
                    filter: creature_card_in_your_graveyard(),
                    together: vec![Together::AtLeast(Amount::Fixed(1))],
                },
            ],
            vec![],
            Effect::sized_tokens(
                token("dtk", token_ids::ZOMBIE_HORROR),
                Amount::Fixed(1),
                Amount::Scaled(
                    Box::new(Amount::Aggregate { over: Objects::ExiledForCost, what: Aggregate::Count }),
                    2,
                ),
            )
            .tapped(),
        )
        .with_text("{1}{B}, Exile one or more creature cards from your graveyard: Create a tapped X/X black Zombie Horror creature token, where X is twice the number of cards exiled this way."),
    )
}
