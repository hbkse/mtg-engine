use crate::helpers::*;
use crate::ids::IIZUKA_THE_RUTHLESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Iizuka the Ruthless: Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
// {2}{R}, Sacrifice a Samurai: Samurai creatures you control gain double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IIZUKA_THE_RUTHLESS, "Iizuka the Ruthless", "{3}{R}{R}", &["Human", "Samurai"], 3, 3)
.legendary()
.with_ability(Ability::bushido(2))
.with_ability(Ability::activated(vec![mana("{2}{R}"), Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Samurai").you_control())], vec![], Effect::gain_keyword(Objects::Matching(creatures_you_control().subtype("Samurai")), Keyword::DoubleStrike)).with_text("{2}{R}, Sacrifice a Samurai: Samurai creatures you control gain double strike until end of turn."))
}
