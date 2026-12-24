use crate::ids::BORROWING_THE_EAST_WIND;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Borrowing the East Wind: Borrowing the East Wind deals X damage to each creature with horsemanship and each player.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        BORROWING_THE_EAST_WIND,
        "Borrowing the East Wind",
        "{X}{G}{G}",
    )
    .spell(
        vec![],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::Several(vec![
                DamageTo::Each(ObjectFilter::creature().with_keyword(Keyword::Horsemanship)),
                DamageTo::Players(PlayerRef::EachPlayer),
            ]),
            amount: Amount::X,
        },
    )
}
