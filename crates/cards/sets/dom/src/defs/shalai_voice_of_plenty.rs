use crate::helpers::*;
use crate::ids::SHALAI_VOICE_OF_PLENTY;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Shalai, Voice of Plenty: Flying
// You, planeswalkers you control, and other creatures you control have hexproof.
// {4}{G}{G}: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHALAI_VOICE_OF_PLENTY,
        "Shalai, Voice of Plenty",
        "{3}{W}",
        &["Angel"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(
        Hexproof,
    ))))
    .with_ability(Ability::grant(planeswalkers_you_control(), Hexproof))
    .with_ability(Ability::grant(creatures_you_control().other(), Hexproof))
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}{G}")],
            vec![],
            plus_one_counter(mtg_engine_core::effect::Objects::Matching(
                creatures_you_control(),
            )),
        )
        .with_text("{4}{G}{G}: Put a +1/+1 counter on each creature you control."),
    )
}
