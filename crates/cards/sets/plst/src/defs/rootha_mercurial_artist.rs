use crate::helpers::*;
use crate::ids::ROOTHA_MERCURIAL_ARTIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Rootha, Mercurial Artist: {2}, Return Rootha to its owner's hand: Copy target instant or sorcery spell you control. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROOTHA_MERCURIAL_ARTIST, "Rootha, Mercurial Artist", "{1}{U}{R}", &["Orc", "Shaman"], 1, 4)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::ReturnThisToHand],
                vec![TargetSpec::object(instant_or_sorcery_spell().you_control())],
                Effect::copy_spell(0),
            )
            .with_text("{2}, Return Rootha to its owner's hand: Copy target instant or sorcery spell you control. You may choose new targets for the copy."),
        )
}
