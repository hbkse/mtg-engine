use crate::helpers::*;
use crate::ids::MUTANT_CHAIN_REACTION;
use crate::token_ids;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Mutant Chain Reaction: Destroy up to one target artifact, enchantment, or creature with flying. Create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::sorcery(MUTANT_CHAIN_REACTION, "Mutant Chain Reaction", "{2}{G}").spell(
        vec![
            TargetSpec::object(ObjectFilter::permanent().any_of(vec![
                any().any_type(&[CardType::Artifact, CardType::Enchantment]),
                any().with_type(CardType::Creature).with_keyword(Flying),
            ]))
            .optional(),
        ],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::create_tokens(token("tmt", token_ids::MUTAGEN), 1),
        ]),
    )
}
