use crate::ids::OZAI_THE_PHOENIX_KING;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Ozai, the Phoenix King: Trample, firebending 4, haste
// If you would lose unspent mana, that mana becomes red instead.
// Ozai has flying and indestructible as long as you have six or more unspent mana.
pub fn card() -> CardDefinition {
    {
        let six_unspent = || Condition::AmountAtLeast {
            amount: Amount::UnspentManaOf(PlayerRef::Controller),
            n: 6,
        };
        CardDefinition::creature(
            OZAI_THE_PHOENIX_KING,
            "Ozai, the Phoenix King",
            "{2}{B}{B}{R}{R}",
            &["Human", "Noble"],
            7,
            7,
        )
        .legendary()
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::firebending(4))
        .with_keywords(&[Keyword::Haste])
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::LoseUnspentMana { who: Who::You },
            instead: Instead::BecomeMana(ManaType::Red),
        }))
        .with_ability(Ability::as_long_as(
            six_unspent(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Flying)),
            },
        ))
        .with_ability(Ability::as_long_as(
            six_unspent(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
            },
        ))
    }
}
