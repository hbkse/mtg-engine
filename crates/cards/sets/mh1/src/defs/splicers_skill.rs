use crate::helpers::*;
use crate::ids::SPLICERS_SKILL;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Splicer's Skill: Create a 3/3 colorless Phyrexian Golem artifact creature token.
// Splice onto instant or sorcery {3}{W} (As you cast an instant or sorcery spell, you may reveal this card from your hand and pay its splice cost. If you do, add this card's effects to that spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPLICERS_SKILL, "Splicer's Skill", "{2}{W}")
        .spell(
            vec![],
            Effect::create_tokens(token("m20", token_ids::PHYREXIAN_GOLEM), 1),
        )
        .with_ability(Ability::splice_onto(
            ObjectFilter::spell().any_type(&[CardType::Instant, CardType::Sorcery]),
            vec![mana("{3}{W}")],
        ))
}
