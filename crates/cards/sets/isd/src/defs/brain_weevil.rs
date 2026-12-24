use crate::helpers::*;
use crate::ids::BRAIN_WEEVIL;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Brain Weevil: Intimidate (This creature can't be blocked except by artifact creatures and/or creatures that share a color with it.)
// Sacrifice this creature: Target player discards two cards. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BRAIN_WEEVIL, "Brain Weevil", "{3}{B}", &["Insect"], 1, 1)
        .with_keywords(&[Keyword::Intimidate])
        .with_ability(Ability::Activated(ActivatedAbility {
            sorcery_speed: true,
            ..ActivatedAbility::new(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::player()],
                discard_for(2, PlayerRef::Target(0)),
            )
        })
        .with_text("Sacrifice this creature: Target player discards two cards. Activate only as a sorcery."))
}
