use crate::ids::SCAVENGER_REGENT_EXUDE_TOXIN;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Scavenger Regent: Flying
// Ward—Discard a card.
// // Exude Toxin: Each non-Dragon creature gets -X/-X until end of turn. (Then shuffle this card into its owner's library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCAVENGER_REGENT_EXUDE_TOXIN,
        "Scavenger Regent",
        "{3}{B}",
        &["Dragon"],
        4,
        4,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ward_with(
        mtg_engine_core::effect::ResolutionCost::Discard { count: 1 },
        "Discard a card.",
    ))
    .with_omen(
        CardDefinition::sorcery(SCAVENGER_REGENT_EXUDE_TOXIN, "Exude Toxin", "{X}{B}{B}")
            .with_subtypes(&["Omen"])
            .spell(
                vec![],
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().not_subtype("Dragon")),
                    power: Amount::Scaled(Box::new(Amount::X), -1),
                    toughness: Amount::Scaled(Box::new(Amount::X), -1),
                },
            ),
    )
}
