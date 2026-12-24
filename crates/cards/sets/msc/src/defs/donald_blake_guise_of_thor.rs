use crate::helpers::*;
use crate::ids::DONALD_BLAKE_GUISE_OF_THOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::ContinuousEffectKind;

// Donald Blake, Guise of Thor: Lifelink
// Power-up — {4}{W}{W}: Put two +1/+1 counters and a flying counter on Donald Blake. He becomes a God Warrior Hero. (He loses all other creature types. Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DONALD_BLAKE_GUISE_OF_THOR,
        "Donald Blake, Guise of Thor",
        "{1}{W}",
        &["Human", "Doctor"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(
        Ability::power_up(
            vec![mana("{4}{W}{W}")],
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
                put_counters(Objects::This, named("flying"), 1),
                // Rules 205.1a / 611.2a: his other creature types are replaced, and
                // with no duration it lasts indefinitely.
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_all_creature_types: true,
                        add_subtypes: strings(&["God", "Warrior", "Hero"]),
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("Power-up — {4}{W}{W}: Put two +1/+1 counters and a flying counter on Donald Blake. He becomes a God Warrior Hero."),
    )
}
