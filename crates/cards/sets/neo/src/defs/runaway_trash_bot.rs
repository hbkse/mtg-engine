use crate::helpers::*;
use crate::ids::RUNAWAY_TRASH_BOT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Runaway Trash-Bot: Trample
// This creature gets +1/+0 for each artifact and/or enchantment card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUNAWAY_TRASH_BOT,
        "Runaway Trash-Bot",
        "{3}",
        &["Construct"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Artifact)
                .with_type(CardType::Enchantment),
        ),
        toughness: Amount::Fixed(0),
    }))
}
