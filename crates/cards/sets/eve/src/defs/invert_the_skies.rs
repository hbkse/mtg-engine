use crate::helpers::*;
use crate::ids::INVERT_THE_SKIES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::ContinuousEffectKind;

// Invert the Skies: Creatures your opponents control lose flying until end of turn if {G} was spent to cast this spell, and creatures you control gain flying until end of turn if {U} was spent to cast this spell. (Do both if {G}{U} was spent.)
pub fn card() -> CardDefinition {
    // Rule 601.2h, judged as it resolves (a copy never had mana spent).
    let spent = |kind: ManaType| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        },
        n: 1,
    };
    CardDefinition::instant(INVERT_THE_SKIES, "Invert the Skies", "{3}{G/U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::when(
                spent(ManaType::Green),
                Effect::until_end_of_turn(
                    Objects::Matching(opponents_creatures()),
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_keywords: vec![Keyword::Flying],
                        ..Default::default()
                    }),
                ),
            ),
            Effect::when(
                spent(ManaType::Blue),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Flying),
            ),
        ]),
    )
}
