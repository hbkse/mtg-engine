use crate::helpers::*;
use crate::ids::VERGE_RANGERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Verge Rangers: First strike
// You may look at the top card of your library any time.
// As long as an opponent controls more lands than you, you may play lands from the top of your library.
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::creature(
        VERGE_RANGERS,
        "Verge Rangers",
        "{2}{W}",
        &["Human", "Scout", "Ranger"],
        3,
        3,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        filter: ObjectFilter::card_in_library()
            .you_control()
            .with_type(CardType::Land)
            .top_of_library(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: Some(Condition::ForAnyPlayer {
            players: PlayerRef::EachOpponent,
            condition: Box::new(Condition::AmountAtLeast {
                amount: Amount::Minus(
                    Box::new(count(lands().controlled_by_that_player())),
                    Box::new(count(lands().you_control())),
                ),
                n: 1,
            }),
        }),
        additional_costs: vec![],
        life_for_mana_value: false,
        exiled_instead_of_graveyard: false,
    }))
}
