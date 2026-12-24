use crate::helpers::*;
use crate::ids::VISHGRAZ_THE_DOOMHIVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Vishgraz, the Doomhive: Menace, toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// When Vishgraz enters, create three 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and "This token can't block."
// Vishgraz gets +1/+1 for each poison counter your opponents have.
pub fn card() -> CardDefinition {
    let poison = || Amount::poison_counters(PlayerRef::EachOpponent);
    CardDefinition::creature(VISHGRAZ_THE_DOOMHIVE, "Vishgraz, the Doomhive", "{2}{W}{B}{G}", &["Phyrexian", "Insect"], 3, 3)
.legendary()
.with_keywords(&[Keyword::Menace])
.with_ability(Ability::toxic(1))
.with_ability(Ability::when_enters(Effect::create_tokens(token("one", token_ids::PHYREXIAN_MITE), 3))
    .with_text("When Vishgraz enters, create three 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and \"This token can't block.\""))
.with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
    filter: ObjectFilter::attached_self(),
    power: poison(),
    toughness: poison(),
}))
}
