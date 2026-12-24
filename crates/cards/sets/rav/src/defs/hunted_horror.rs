use crate::helpers::*;
use crate::ids::HUNTED_HORROR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Hunted Horror: Trample
// When this creature enters, target opponent creates two 3/3 green Centaur creature tokens with protection from black.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HUNTED_HORROR, "Hunted Horror", "{B}{B}", &["Horror"], 7, 7)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::create_tokens_for(
                    PlayerRef::Target(0),
                    token("rav", token_ids::CENTAUR_3_3_GREEN_PROTECTION_FROM_BLACK),
                    Amount::Fixed(2),
                ),
            )
            .with_text("When this creature enters, target opponent creates two 3/3 green Centaur creature tokens with protection from black."),
        )
}
