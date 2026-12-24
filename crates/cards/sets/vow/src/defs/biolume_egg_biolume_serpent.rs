use crate::helpers::*;
use crate::ids::BIOLUME_EGG_BIOLUME_SERPENT;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Defender, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Biolume Egg: Defender
// When this creature enters, scry 2.
// When you sacrifice this creature, return it to the battlefield transformed under its owner's control at the beginning of the next end step.
// // Biolume Serpent: Sacrifice two Islands: This creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIOLUME_EGG_BIOLUME_SERPENT,
        "Biolume Egg",
        "{2}{U}",
        &["Serpent", "Egg"],
        0,
        4,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::when_enters(Effect::scry(2)).with_text("When this creature enters, scry 2."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::attached_self()),
            vec![],
            // Rule 603.10a.
            at_next_end_step(Effect::put_onto_battlefield_transformed(
                Objects::Triggering,
                PlayerRef::OwnerOf(That::Triggering),
                None,
            )),
        )
        .with_text("When you sacrifice this creature, return it to the battlefield transformed under its owner's control at the beginning of the next end step."),
    )
    .with_back_face(
        CardDefinition::creature(
            BIOLUME_EGG_BIOLUME_SERPENT,
            "Biolume Serpent",
            "",
            &["Serpent"],
            4,
            4,
        )
        .with_color_indicator(&[mtg_engine_core::mana::Color::Blue])
        .with_ability(
            Ability::activated(
                vec![
                    Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Island")),
                    Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Island")),
                ],
                vec![],
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            )
            .with_text("Sacrifice two Islands: This creature can't be blocked this turn."),
        ),
    )
}
