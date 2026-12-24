use crate::helpers::*;
use crate::ids::URZAS_SAGA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Urza's Saga: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — This Saga gains "{T}: Add {C}."
// II — This Saga gains "{2}, {T}: Create a 0/0 colorless Construct artifact creature token with 'This token gets +1/+1 for each artifact you control.'"
// III — Search your library for an artifact card with mana cost {0} or {1}, put it onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    // No duration: the Saga has it for as long as it's this object (rule
    // 611.2a).
    let gains = |ability: Ability| Effect::Continuous {
        what: Objects::This,
        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
            add_abilities: vec![ability],
            ..Default::default()
        }),
        until_end_of_turn: false,
    };
    CardDefinition::land(URZAS_SAGA, "Urza's Saga")
        .also_type(CardType::Enchantment)
        .with_subtypes(&["Urza's", "Saga"])
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                gains(Ability::tap_for_mana(ManaType::Colorless)),
            )
            .with_text("I — This Saga gains \"{T}: Add {C}.\""),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                gains(
                    Ability::activated(
                        vec![mana("{2}"), Cost::Tap],
                        vec![],
                        Effect::create_tokens(token("mh2", token_ids::CONSTRUCT_0_0_COLORLESS), 1),
                    )
                    .with_text("{2}, {T}: Create a 0/0 colorless Construct artifact creature token with 'This token gets +1/+1 for each artifact you control.'"),
                ),
            )
            .with_text("II — This Saga gains \"{2}, {T}: Create a 0/0 colorless Construct artifact creature token with 'This token gets +1/+1 for each artifact you control.'\""),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Artifact)
                        .mana_cost_among(&["{0}", "{1}"]),
                    1,
                    CardDestination::Battlefield,
                ),
            )
            .with_text("III — Search your library for an artifact card with mana cost {0} or {1}, put it onto the battlefield, then shuffle."),
        )
}
