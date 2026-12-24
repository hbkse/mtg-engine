use crate::ids::DAY_OF_BLACK_SUN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Day of Black Sun: Each creature with mana value X or less loses all abilities until end of turn. Destroy those creatures.
pub fn card() -> CardDefinition {
    // Losing abilities doesn't change a mana value, so "those creatures"
    // are the ones the filter still matches.
    let those = || Objects::Matching(ObjectFilter::creature().max_mana_value_amount(Amount::X));
    CardDefinition::sorcery(DAY_OF_BLACK_SUN, "Day of Black Sun", "{X}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 611.2c: the affected set is fixed as the effect begins.
            Effect::Continuous {
                what: those(),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    lose_all_abilities: true,
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::Destroy(those()),
        ]),
    )
}
