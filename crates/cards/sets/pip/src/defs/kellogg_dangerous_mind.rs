use crate::helpers::*;
use crate::ids::KELLOGG_DANGEROUS_MIND;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kellogg, Dangerous Mind: First strike, haste
// Whenever Kellogg attacks, create a Treasure token.
// Sacrifice five Treasures: Gain control of target creature for as long as you control Kellogg. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KELLOGG_DANGEROUS_MIND, "Kellogg, Dangerous Mind", "{1}{B}{R}", &["Human", "Mercenary"], 3, 2).legendary().with_keywords(&[Keyword::FirstStrike, Keyword::Haste]).with_ability(Ability::triggered(Trigger::this_attacks(), vec![], Effect::create_tokens(token("pip", token_ids::TREASURE), 1)).with_text("Whenever Kellogg attacks, create a Treasure token.")).with_ability(Ability::activated_sorcery(// Five sacrifices, each a different Treasure.
std::iter::repeat_n(Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Treasure")), 5).collect(), vec![TargetSpec::creature()], Effect::ForAsLongAs { condition: ForAsLongAs::YouControlSource, effect: Box::new(Effect::GainControl { what: Objects::Target(0), player: PlayerRef::Controller, until_end_of_turn: true }) }).with_text("Sacrifice five Treasures: Gain control of target creature for as long as you control Kellogg. Activate only as a sorcery."))
}
