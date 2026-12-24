use crate::helpers::{tap_mana_ability, token_copy};
use crate::ids::OSGOOD_OPERATION_DOUBLE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Osgood, Operation Double: When you cast this spell, create a token that's a copy of it, except it isn't legendary.
// {T}: Add {C}. Spend this mana only to cast an artifact spell or activate an ability of an artifact.
// Paradox — Whenever you cast a spell from anywhere other than your hand, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(OSGOOD_OPERATION_DOUBLE, "Osgood, Operation Double", "{2}{U}{U}", &["Human", "Alien", "Shapeshifter"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::you_cast_this_spell(),
                vec![],
                token_copy(
                    Objects::Triggering,
                    CopyExceptions {
                        not_legendary: true,
                        ..Default::default()
                    },
                ),
            )
            .with_text("When you cast this spell, create a token that's a copy of it, except it isn't legendary."),
        )
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Colorless]),
            // Rule 106.6.
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().with_type(CardType::Artifact)),
                abilities_of: Some(ObjectFilter::permanent().with_type(CardType::Artifact)),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().not_cast_from_hand()),
                vec![],
                Effect::investigate(),
            )
            .with_text("Paradox — Whenever you cast a spell from anywhere other than your hand, investigate."),
        )
}
