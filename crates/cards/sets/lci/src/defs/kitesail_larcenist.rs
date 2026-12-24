use crate::helpers::*;
use crate::ids::KITESAIL_LARCENIST;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, ForAsLongAs, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Kitesail Larcenist: Flying, ward {1}
// When this creature enters, for each player, choose up to one other target artifact or creature that player controls. For as long as this creature remains on the battlefield, the chosen permanents become Treasure artifacts with "{T}, Sacrifice this artifact: Add one mana of any color" and lose all other abilities.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KITESAIL_LARCENIST,
        "Kitesail Larcenist",
        "{2}{U}",
        &["Human", "Pirate"],
        2,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(Ability::ward("{1}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(artifact_or_creature().other()).one_per_controller()],
            // Rule 611.2b: while this creature remains on the battlefield.
            Effect::ForAsLongAs {
                condition: ForAsLongAs::SourceRemainsOnBattlefield,
                effect: Box::new(Effect::Continuous {
                    what: Objects::EachTarget,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_types: Some(vec![CardType::Artifact]),
                        set_subtypes: Some(strings(&["Treasure"])),
                        lose_all_abilities: true,
                        add_abilities: vec![crate::tokens::sacrifice_for_mana(1)],
                        ..Default::default()
                    }),
                    // `ForAsLongAs` replaces the "until end of turn" duration.
                    until_end_of_turn: true,
                }),
            },
        )
        .with_text("When this creature enters, for each player, choose up to one other target artifact or creature that player controls. For as long as this creature remains on the battlefield, the chosen permanents become Treasure artifacts with \"{T}, Sacrifice this artifact: Add one mana of any color\" and lose all other abilities."),
    )
}
