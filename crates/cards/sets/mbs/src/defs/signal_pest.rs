use crate::ids::SIGNAL_PEST;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Signal Pest: Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
// This creature can't be blocked except by creatures with flying or reach.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIGNAL_PEST, "Signal Pest", "{1}", &["Pest"], 0, 1)
        .also_type(CardType::Artifact)
        .with_ability(Ability::battle_cry())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlockedBy(
                ObjectFilter::creature()
                    .without_keyword(Keyword::Flying)
                    .without_keyword(Keyword::Reach),
            ),
        }))
}
