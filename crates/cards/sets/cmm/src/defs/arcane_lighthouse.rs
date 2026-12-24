use crate::helpers::*;
use crate::ids::ARCANE_LIGHTHOUSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::state::*;

// Arcane Lighthouse: {T}: Add {C}.
// {1}, {T}: Until end of turn, creatures your opponents control lose hexproof and shroud and can't have hexproof or shroud.
pub fn card() -> CardDefinition {
    let cant_have = |keyword| {
        Effect::rule_about(Objects::named("theirs"), |filter| {
            StaticAbility::CantHaveKeyword { filter, keyword }
        })
    };
    CardDefinition::land(ARCANE_LIGHTHOUSE, "Arcane Lighthouse")
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            // Ruling: only the creatures they control as it resolves.
            Effect::seq(vec![
                Effect::call("theirs", Objects::Matching(opponents_creatures())),
                Effect::until_end_of_turn(
                    Objects::named("theirs"),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Hexproof, Keyword::Shroud],
                        ..Default::default()
                    }),
                ),
                cant_have(Keyword::Hexproof),
                cant_have(Keyword::Shroud),
            ]),
        )
        .with_text("{1}, {T}: Until end of turn, creatures your opponents control lose hexproof and shroud and can't have hexproof or shroud."),
    )
}
