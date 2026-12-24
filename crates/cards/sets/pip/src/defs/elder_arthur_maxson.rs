use crate::helpers::*;
use crate::ids::ELDER_ARTHUR_MAXSON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elder Arthur Maxson: Creature tokens you control have training. (Whenever a creature token you control attacks with another creature with greater power, put a +1/+1 counter on that token.)
// Blind Betrayal — Sacrifice another creature: Elder Arthur Maxson gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELDER_ARTHUR_MAXSON, "Elder Arthur Maxson", "{1}{W}{B}", &["Human", "Knight"], 4, 2).legendary().with_ability(have(creatures_you_control().token(true), Ability::training())).with_ability(Ability::activated(vec![Cost::SacrificeMatching(ObjectFilter::creature().other())], vec![], Effect::gain_keyword(Objects::This, Keyword::Indestructible)).with_text("Blind Betrayal — Sacrifice another creature: Elder Arthur Maxson gains indestructible until end of turn."))
}
