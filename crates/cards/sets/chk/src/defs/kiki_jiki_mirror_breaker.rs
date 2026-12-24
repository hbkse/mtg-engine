use crate::helpers::*;
use crate::ids::KIKI_JIKI_MIRROR_BREAKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Kiki-Jiki, Mirror Breaker: Haste
// {T}: Create a token that's a copy of target nonlegendary creature you control, except it has haste. Sacrifice it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KIKI_JIKI_MIRROR_BREAKER, "Kiki-Jiki, Mirror Breaker", "{2}{R}{R}{R}", &["Goblin", "Shaman"], 2, 2)
.legendary()
.with_keywords(&[Keyword::Haste])
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(creatures_you_control().not_supertype(Supertype::Legendary))], Effect::seq(vec![
    token_copy(Objects::Target(0), CopyExceptions { add_abilities: vec![Ability::Keyword(Keyword::Haste)], ..Default::default() }).named("created"),
    at_next_end_step(Effect::sacrifice(Objects::named("created"))),
])).with_text("{T}: Create a token that's a copy of target nonlegendary creature you control, except it has haste. Sacrifice it at the beginning of the next end step."))
}
