use crate::helpers::*;
use crate::ids::INFESTED_ROOTHOLD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Infested Roothold: Defender (This creature can't attack.)
// Protection from artifacts
// Whenever an opponent casts an artifact spell, you may create a 1/1 green Insect creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INFESTED_ROOTHOLD, "Infested Roothold", "{4}{G}", &["Wall"], 0, 3)
.with_keywords(&[Keyword::Defender])
.with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
    ))
.with_ability(Ability::triggered(Trigger::casts(Who::Opponent, ObjectFilter::spell().with_type(CardType::Artifact)), vec![], Effect::Optional { effect: Box::new(Effect::create_tokens(token("dst", token_ids::INSECT_1_1_GREEN), 1)) }).with_text("Whenever an opponent casts an artifact spell, you may create a 1/1 green Insect creature token."))
}
