use crate::helpers::*;
use crate::ids::RENOWNED_WEAPONSMITH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType::Colorless};
use mtg_engine_core::target::ObjectFilter;

// Renowned Weaponsmith: {T}: Add {C}{C}. Spend this mana only to cast artifact spells or activate abilities of artifacts.
// {U}, {T}: Search your library for a card named Heart-Piercer Bow or Vial of Dragonfire, reveal it, put it into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENOWNED_WEAPONSMITH,
        "Renowned Weaponsmith",
        "{1}{U}",
        &["Human", "Artificer"],
        1,
        3,
    )
    // Rule 106.6.
    .with_ability(tap_mana_ability(Effect::ProduceMana {
        mana: ManaProduce::Fixed(vec![Colorless, Colorless]),
        restriction: Some(ManaRestriction {
            spells: Some(ObjectFilter::spell().with_type(Artifact)),
            // "Artifacts" without a zone are permanents (109.2), not cards elsewhere.
            abilities_of: Some(artifact()),
            ..Default::default()
        }),
        rider: None,
        persistent: false,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U}"), Cost::Tap],
            vec![],
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().any_of(vec![
                    ObjectFilter::card_in_library().named("Heart-Piercer Bow"),
                    ObjectFilter::card_in_library().named("Vial of Dragonfire"),
                ]),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Hand,
            },
        )
        .with_text("{U}, {T}: Search your library for a card named Heart-Piercer Bow or Vial of Dragonfire, reveal it, put it into your hand, then shuffle."),
    )
}
