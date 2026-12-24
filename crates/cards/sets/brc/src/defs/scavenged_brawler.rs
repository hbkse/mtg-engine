use crate::helpers::*;
use crate::ids::SCAVENGED_BRAWLER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Scavenged Brawler: Flying, vigilance, trample, lifelink
// {5}, Exile this card from your graveyard: Choose target creature. Put four +1/+1 counters, a flying counter, a vigilance counter, a trample counter, and a lifelink counter on that creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let counter = |kind: &str| put_counters(Objects::Target(0), named(kind), 1);
    CardDefinition::creature(SCAVENGED_BRAWLER, "Scavenged Brawler", "{6}", &["Construct"], 4, 4)
.also_type(CardType::Artifact)
.with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Trample, Keyword::Lifelink])
.with_ability(renew(
    "{5}",
    vec![TargetSpec::creature()],
    Effect::seq(vec![
        put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 4),
        counter("flying"),
        counter("vigilance"),
        counter("trample"),
        counter("lifelink"),
    ]),
    "{5}, Exile this card from your graveyard: Choose target creature. Put four +1/+1 counters, a flying counter, a vigilance counter, a trample counter, and a lifelink counter on that creature. Activate only as a sorcery.",
))
}
