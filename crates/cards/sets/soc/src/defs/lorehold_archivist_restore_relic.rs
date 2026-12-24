use crate::helpers::*;
use crate::ids::LOREHOLD_ARCHIVIST_RESTORE_RELIC;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lorehold Archivist: First strike
// At the beginning of your upkeep, if there are three or more artifact and/or creature cards in your graveyard, this creature becomes prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Restore Relic: Exile target artifact or creature card from your graveyard. Create a token that's a copy of it.
pub fn card() -> CardDefinition {
    let cards = || {
        ObjectFilter::card_in_graveyard()
            .you_own()
            .any_type(&[CardType::Artifact, CardType::Creature])
    };
    CardDefinition::creature(
        LOREHOLD_ARCHIVIST_RESTORE_RELIC,
        "Lorehold Archivist",
        "{1}{R}{W}",
        &["Dwarf", "Artificer"],
        3,
        2,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_upkeep(),
            Condition::AmountAtLeast {
                amount: count(cards()),
                n: 3,
            },
            vec![],
            Effect::BecomePrepared(Objects::This),
        )
        .with_text("At the beginning of your upkeep, if there are three or more artifact and/or creature cards in your graveyard, this creature becomes prepared."),
    )
    .with_prepare_spell(
        CardDefinition::sorcery(
            LOREHOLD_ARCHIVIST_RESTORE_RELIC,
            "Restore Relic",
            "{2}{R}{W}",
        )
        .spell(
            vec![TargetSpec::object(cards())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                token_copy(Objects::named("exiled"), Default::default()),
            ]),
        ),
    )
}
