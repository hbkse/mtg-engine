use crate::helpers::*;
use crate::ids::CRYSTAL_BARRICADE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};

// Crystal Barricade: Defender. You have hexproof. Prevent all noncombat damage that would be dealt to other creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRYSTAL_BARRICADE,
        "Crystal Barricade",
        "{1}{W}",
        &["Wall"],
        0,
        4,
    )
    .also_type(Artifact)
    .with_keywords(&[Defender])
    .with_ability(Ability::Static(StaticAbility::you_have(Ability::Keyword(
        Hexproof,
    ))))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: Some(false),
        to: Some(creatures_you_control().other()),
        from: None,
        to_player: None,
        amount: Default::default(),
    }))
}
