use crate::ids::TROMOKRATIS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tromokratis: Tromokratis has hexproof unless it's attacking or blocking.
// Tromokratis can't be blocked unless all creatures defending player controls block it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TROMOKRATIS, "Tromokratis", "{5}{U}{U}", &["Kraken"], 8, 8)
        .legendary()
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::creature().in_combat(),
            })),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Hexproof)),
            },
        ))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedUnlessAllBlock,
        }))
}
