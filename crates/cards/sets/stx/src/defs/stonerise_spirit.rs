use crate::helpers::*;
use crate::ids::STONERISE_SPIRIT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stonerise Spirit: Flying
// {4}, Exile a card from your graveyard: Target creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STONERISE_SPIRIT,
        "Stonerise Spirit",
        "{1}{W}",
        &["Spirit", "Bird"],
        1,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![
                mana("{4}"),
                Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own()),
            ],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Flying),
        )
        .with_text("{4}, Exile a card from your graveyard: Target creature gains flying until end of turn."),
    )
}
