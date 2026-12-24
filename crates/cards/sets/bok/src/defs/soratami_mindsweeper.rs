use crate::helpers::*;
use crate::ids::SORATAMI_MINDSWEEPER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Soratami Mindsweeper: Flying
// {2}, Return a land you control to its owner's hand: Target player mills two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SORATAMI_MINDSWEEPER,
        "Soratami Mindsweeper",
        "{3}{U}",
        &["Moonfolk", "Wizard"],
        1,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::return_permanent(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_text(
            "{2}, Return a land you control to its owner's hand: Target player mills two cards.",
        ),
    )
}
