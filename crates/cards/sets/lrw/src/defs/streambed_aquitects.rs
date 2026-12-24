use crate::ids::STREAMBED_AQUITECTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Streambed Aquitects: {T}: Target Merfolk creature gets +1/+1 and gains islandwalk until end of turn. (It can't be blocked as long as defending player controls an Island.)
// {T}: Target land becomes an Island until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STREAMBED_AQUITECTS,
        "Streambed Aquitects",
        "{1}{U}{U}",
        &["Merfolk", "Scout"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().subtype("Merfolk"))],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::gain_keyword(Objects::Target(0), Keyword::Islandwalk),
            ]),
        )
        .with_text("{T}: Target Merfolk creature gets +1/+1 and gains islandwalk until end of turn. (It can't be blocked as long as defending player controls an Island.)"),
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Land),
            )],
            // Rule 305.7: it's an Island instead of its other land types.
            Effect::until_end_of_turn(
                Objects::Target(0),
                ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_subtypes: Some(vec!["Island".to_string()]),
                    ..Default::default()
                }),
            ),
        )
        .with_text("{T}: Target land becomes an Island until end of turn."),
    )
}
