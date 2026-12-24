use crate::helpers::*;
use crate::ids::GREAT_HALL_OF_THE_BIBLIOPLEX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CharacteristicChanges, Condition, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Great Hall of the Biblioplex: {T}: Add {C}.
// {T}, Pay 1 life: Add one mana of any color. Spend this mana only to cast an instant or sorcery spell.
// {5}: If this land isn't a creature, it becomes a 2/4 Wizard creature with "Whenever you cast an instant or sorcery spell, this creature gets +1/+0 until end of turn." It's still a land.
pub fn card() -> CardDefinition {
    CardDefinition::land(GREAT_HALL_OF_THE_BIBLIOPLEX, "Great Hall of the Biblioplex")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(instant_or_sorcery_mana(
            vec![Cost::Tap, Cost::PayLife(1)],
            ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{5}")],
                vec![],
                Effect::when(
                    Condition::Not(Box::new(Condition::Matches {
                        what: Objects::This,
                        filter: ObjectFilter::creature(),
                    })),
                    // No duration: it lasts indefinitely (rule 611.2a).
                    Effect::Continuous {
                        what: Objects::This,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![Creature],
                            add_subtypes: vec!["Wizard".to_string()],
                            set_base_pt: Some((2, 4)),
                            add_abilities: vec![Ability::triggered(
                                you_cast_instant_or_sorcery(),
                                vec![],
                                Effect::pump_self(1, 0),
                            )
                            .with_text("Whenever you cast an instant or sorcery spell, this creature gets +1/+0 until end of turn.")],
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ),
            )
            .with_text("{5}: If this land isn't a creature, it becomes a 2/4 Wizard creature with \"Whenever you cast an instant or sorcery spell, this creature gets +1/+0 until end of turn.\" It's still a land."),
        )
}
