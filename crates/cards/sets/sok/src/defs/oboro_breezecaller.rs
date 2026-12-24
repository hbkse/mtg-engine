use crate::helpers::*;
use crate::ids::OBORO_BREEZECALLER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Oboro Breezecaller: Flying
// {2}, Return a land you control to its owner's hand: Untap target land.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBORO_BREEZECALLER,
        "Oboro Breezecaller",
        "{1}{U}",
        &["Moonfolk", "Wizard"],
        1,
        1,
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
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            Effect::Untap(Objects::Target(0)),
        )
        .with_text("{2}, Return a land you control to its owner's hand: Untap target land."),
    )
}
