use crate::helpers::*;
use crate::ids::FERAL_DEATHGORGER_DUSK_SIGHT;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Deathtouch, Flying},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Feral Deathgorger: Flying, deathtouch
// When this creature enters, exile up to two target cards from a single graveyard.
// // Dusk Sight: Put a +1/+1 counter on up to one target creature. Draw a card. (Then shuffle this card into its owner's library.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FERAL_DEATHGORGER_DUSK_SIGHT,
        "Feral Deathgorger",
        "{5}{B}",
        &["Dragon"],
        3,
        5,
    )
    .with_keywords(&[Flying, Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(),
                TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .optional()
                    .same_zone_as(0),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                Effect::exile(Objects::Target(1)),
            ]),
        )
        .with_text(
            "When this creature enters, exile up to two target cards from a single graveyard.",
        ),
    )
    .with_omen(
        CardDefinition::sorcery(FERAL_DEATHGORGER_DUSK_SIGHT, "Dusk Sight", "{1}{B}")
            .with_subtypes(&["Omen"])
            .spell(
                vec![TargetSpec::creature().optional()],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::Target(0)),
                    Effect::draw(1),
                ]),
            ),
    )
}
