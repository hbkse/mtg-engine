use crate::helpers::mana;
use crate::ids::HAUNTWOODS_SHRIEKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Hauntwoods Shrieker: Whenever this creature attacks, manifest dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
// {1}{G}: Reveal target face-down permanent. If it's a creature card, you may turn it face up.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HAUNTWOODS_SHRIEKER,
        "Hauntwoods Shrieker",
        "{1}{G}{G}",
        &["Beast", "Mutant"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::manifest_dread())
            .with_text("Whenever this creature attacks, manifest dread."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::object(ObjectFilter::permanent().face_down(true))],
            Effect::seq(vec![
                Effect::Reveal(Objects::Target(0)),
                // Rule 708.12: its card, ignoring the face-down
                // characteristics.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::permanent()
                            .with(Predicate::TypeFaceUp(vec![CardType::Creature])),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::TurnFaceUp(Objects::Target(0))),
                    },
                ),
            ]),
        )
        .with_text(
            "{1}{G}: Reveal target face-down permanent. If it's a creature card, you may turn it face up.",
        ),
    )
}
