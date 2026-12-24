use crate::helpers::*;
use crate::ids::DALAKOS_CRAFTER_OF_WONDERS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Dalakos, Crafter of Wonders: {T}: Add {C}{C}. Spend this mana only to cast artifact spells or activate abilities of artifacts.
// Equipped creatures you control have flying and haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DALAKOS_CRAFTER_OF_WONDERS,
        "Dalakos, Crafter of Wonders",
        "{1}{U}{R}",
        &["Merfolk", "Artificer"],
        2,
        4,
    )
    .legendary()
    // Rule 106.6.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![ManaType::Colorless, ManaType::Colorless]),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
            // "Artifacts" without a zone are permanents (109.2), not cards elsewhere.
            abilities_of: Some(artifact()),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_ability(Ability::grant(
        ObjectFilter::creature().you_control().equipped(true),
        Keyword::Flying,
    ))
    .with_ability(Ability::grant(
        ObjectFilter::creature().you_control().equipped(true),
        Keyword::Haste,
    ))
}
