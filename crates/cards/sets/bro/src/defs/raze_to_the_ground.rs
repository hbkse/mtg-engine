use crate::ids::RAZE_TO_THE_GROUND;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Raze to the Ground: This spell can't be countered.
// Destroy target artifact. If its mana value was 1 or less, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RAZE_TO_THE_GROUND, "Raze to the Ground", "{2}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Artifact),
            )],
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                // Rule 608.2h: its mana value as it last existed.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::in_zone(mtg_engine_core::target::FilterZone::Any)
                            .max_mana_value(1),
                    },
                    Effect::draw(1),
                ),
            ]),
        )
}
