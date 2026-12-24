use crate::ids::FAERIE_MACABRE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Faerie Macabre: Flying
// Discard this card: Exile up to two target cards from graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FAERIE_MACABRE,
        "Faerie Macabre",
        "{1}{B}{B}",
        &["Faerie", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardThis],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).up_to(Amount::Fixed(2))],
            Effect::Exile {
                what: Objects::EachTarget,
                until_source_leaves: false,
            },
        )
        .with_text("Discard this card: Exile up to two target cards from graveyards."),
    )
}
