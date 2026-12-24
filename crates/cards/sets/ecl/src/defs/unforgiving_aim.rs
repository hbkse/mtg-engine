use crate::helpers::*;
use crate::ids::UNFORGIVING_AIM;
use crate::token_ids;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unforgiving Aim: Choose one —
// • Destroy target creature with flying.
// • Destroy target enchantment.
// • Create a 2/2 black and green Elf creature token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNFORGIVING_AIM, "Unforgiving Aim", "{2}{G}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (
            vec![],
            Effect::create_tokens(token("ecl", token_ids::ELF_2_2_BLACK_GREEN), 1),
        ),
    ])
}
