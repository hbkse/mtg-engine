use crate::helpers::*;
use crate::ids::BOOMER_SCRAPPER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Boomer Scrapper: Whenever this creature enters or attacks, you lose 1 life and create a Junk token. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of your library. You may play that card this turn. Activate only as a sorcery.")
// Whenever a token you control leaves the battlefield, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BOOMER_SCRAPPER, "Boomer Scrapper", "{1}{B}{R}", &["Human", "Soldier"], 1, 1).with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]), vec![], Effect::seq(vec![lose(1, PlayerRef::Controller), Effect::create_tokens(token("pip", token_ids::JUNK), 1)])).with_text("Whenever this creature enters or attacks, you lose 1 life and create a Junk token.")).with_ability(Ability::triggered(Trigger::leaves_battlefield(ObjectFilter::permanent().you_control().token(true)), vec![], plus_one_counter(Objects::This)).with_text("Whenever a token you control leaves the battlefield, put a +1/+1 counter on this creature."))
}
