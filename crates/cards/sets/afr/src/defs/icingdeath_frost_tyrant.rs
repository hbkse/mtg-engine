use crate::helpers::*;
use crate::ids::ICINGDEATH_FROST_TYRANT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Icingdeath, Frost Tyrant: Flying, vigilance
// When Icingdeath, Frost Tyrant dies, create Icingdeath, Frost Tongue, a legendary white Equipment artifact token with "Equipped creature gets +2/+0," "Whenever equipped creature attacks, tap target creature defending player controls," and equip {2}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ICINGDEATH_FROST_TYRANT, "Icingdeath, Frost Tyrant", "{2}{W}{W}", &["Dragon"], 4, 3)
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::triggered(
        Trigger::this_dies(),
        vec![],
        Effect::create_tokens(token("afr", token_ids::ICINGDEATH_FROST_TONGUE), 1),
    )
    .with_text("When Icingdeath, Frost Tyrant dies, create Icingdeath, Frost Tongue, a legendary white Equipment artifact token with \"Equipped creature gets +2/+0,\" \"Whenever equipped creature attacks, tap target creature defending player controls,\" and equip {2}."))
}
