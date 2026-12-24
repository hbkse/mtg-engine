use crate::helpers::*;
use crate::ids::CHROMIUM_THE_MUTABLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Chromium, the Mutable: Flash
// This spell can't be countered.
// Flying
// Discard a card: Until end of turn, Chromium becomes a Human with base power and toughness 1/1, loses all abilities, and gains hexproof. It can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHROMIUM_THE_MUTABLE,
        "Chromium, the Mutable",
        "{4}{W}{U}{B}",
        &["Elder", "Dragon"],
        7,
        7,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::Static(StaticAbility::cant_be_countered(
        ObjectFilter::spell().this(),
    )))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            Effect::seq(vec![
                // Rule 205.1b: becoming a Human replaces its creature types.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_all_creature_types: true,
                        add_subtypes: strings(&["Human"]),
                        set_base_pt: Some((1, 1)),
                        lose_all_abilities: true,
                        add_abilities: vec![Ability::Keyword(Keyword::Hexproof)],
                        ..Default::default()
                    }),
                    until_end_of_turn: true,
                },
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Discard a card: Until end of turn, Chromium becomes a Human with base power and toughness 1/1, loses all abilities, and gains hexproof. It can't be blocked this turn."),
    )
}
