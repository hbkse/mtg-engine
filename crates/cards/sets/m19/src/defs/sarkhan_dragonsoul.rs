use crate::helpers::*;
use crate::ids::SARKHAN_DRAGONSOUL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sarkhan, Dragonsoul: +2: Sarkhan deals 1 damage to each opponent and each creature your opponents control.
// −3: Sarkhan deals 4 damage to target player or planeswalker.
// −9: Search your library for any number of Dragon creature cards, put them onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        SARKHAN_DRAGONSOUL,
        "Sarkhan, Dragonsoul",
        "{4}{R}{R}",
        "Sarkhan",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            // Rule 120.4d: one instruction, all at once.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Players(PlayerRef::EachOpponent),
                    DamageTo::Each(opponents_creatures()),
                ]),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("+2: Sarkhan deals 1 damage to each opponent and each creature your opponents control."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(4, 0),
        )
        .with_text("−3: Sarkhan deals 4 damage to target player or planeswalker."),
    )
    .with_ability(
        Ability::loyalty(
            -9,
            vec![],
            // Rule 701.23a: a search, then the shuffle.
            Effect::search_library(ObjectFilter::card_in_library() .with_type(CardType::Creature) .subtype("Dragon"), u32::MAX, CardDestination::Battlefield),
        )
        .with_text("−9: Search your library for any number of Dragon creature cards, put them onto the battlefield, then shuffle."),
    )
}
