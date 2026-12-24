use crate::helpers::*;
use crate::ids::BLOODFIRE_ENFORCERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Bloodfire Enforcers: This creature has first strike and trample as long as an instant card and a sorcery card are in your graveyard.
pub fn card() -> CardDefinition {
    let both = || {
        let has = |t: CardType| Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().you_own().with_type(t)),
            n: 1,
        };
        Condition::All(vec![has(CardType::Instant), has(CardType::Sorcery)])
    };
    CardDefinition::creature(
        BLOODFIRE_ENFORCERS,
        "Bloodfire Enforcers",
        "{3}{R}",
        &["Human", "Monk"],
        5,
        2,
    )
    .with_ability(self_static(
        both(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::FirstStrike)),
        },
    ))
    .with_ability(self_static(
        both(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Trample)),
        },
    ))
}
