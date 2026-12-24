use crate::ids::VOLDAREN_PARIAH_ABOLISHER_OF_BLOODLINES;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voldaren Pariah: Flying
// Sacrifice three other creatures: Transform this creature.
// Madness {B}{B}{B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
// // Abolisher of Bloodlines: Flying
// When this creature transforms into Abolisher of Bloodlines, target opponent sacrifices three creatures of their choice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VOLDAREN_PARIAH_ABOLISHER_OF_BLOODLINES,
        "Voldaren Pariah",
        "{3}{B}{B}",
        &["Vampire", "Horror"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::sacrifice_permanents(
                ObjectFilter::creature().other(),
                3,
                vec![],
            )],
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("Sacrifice three other creatures: Transform this creature."),
    )
    .with_ability(Ability::madness("{B}{B}{B}"))
    .with_back_face(
        CardDefinition::creature(
            VOLDAREN_PARIAH_ABOLISHER_OF_BLOODLINES,
            "Abolisher of Bloodlines",
            "",
            &["Eldrazi", "Vampire"],
            6,
            5,
        )
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::transforms_into_this(),
                vec![TargetSpec::opponent()],
                Effect::PlayerSacrifices {
                    player: PlayerRef::Target(0),
                    filter: ObjectFilter::creature(),
                    count: Amount::Fixed(3),
                },
            )
            .with_text("When this creature transforms into Abolisher of Bloodlines, target opponent sacrifices three creatures of their choice."),
        ),
    )
}
