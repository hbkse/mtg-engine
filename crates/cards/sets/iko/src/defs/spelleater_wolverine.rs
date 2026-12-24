use crate::helpers::*;
use crate::ids::SPELLEATER_WOLVERINE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spelleater Wolverine: This creature has double strike as long as there are three or more instant and/or sorcery cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLEATER_WOLVERINE,
        "Spelleater Wolverine",
        "{2}{R}",
        &["Wolverine"],
        3,
        2,
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Instant, CardType::Sorcery]),
            ),
            n: 3,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::DoubleStrike)),
        },
    ))
}
