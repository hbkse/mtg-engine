use crate::helpers::*;
use crate::ids::UNSEEN_WALKER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Unseen Walker: Forestwalk (This creature can't be blocked as long as defending player controls a Forest.)
// {1}{G}{G}: Target creature gains forestwalk until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(UNSEEN_WALKER, "Unseen Walker", "{1}{G}", &["Dryad"], 1, 1)
        .with_keywords(&[Keyword::Forestwalk])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{G}{G}")],
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Forestwalk),
            )
            .with_text("{1}{G}{G}: Target creature gains forestwalk until end of turn."),
        )
}
