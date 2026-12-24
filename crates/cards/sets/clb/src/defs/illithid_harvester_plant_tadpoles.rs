use crate::ids::ILLITHID_HARVESTER_PLANT_TADPOLES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Illithid Harvester: Ceremorphosis — When this creature enters, turn any number of target tapped nontoken creatures face down. They're 2/2 Horror creatures.
// // Plant Tadpoles: Tap X target creatures. They don't untap during their controllers' next untap steps. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ILLITHID_HARVESTER_PLANT_TADPOLES, "Illithid Harvester", "{4}{U}", &["Horror"], 4, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(ObjectFilter::creature().tapped(true).token(false)).any_number()],
                // Rule 708.2.
                Effect::TurnFaceDownAs {
                    what: Objects::EachTarget,
                    face_down: FaceDown::stated(2, 2, Some("Horror")),
                },
            )
            .with_text("Ceremorphosis — When this creature enters, turn any number of target tapped nontoken creatures face down. They're 2/2 Horror creatures."),
        )
        .with_adventure(
            CardDefinition::sorcery(ILLITHID_HARVESTER_PLANT_TADPOLES, "Plant Tadpoles", "{X}{U}{U}")
                .with_subtypes(&["Adventure"])
                .spell(
                    // Rule 107.3a: exactly X of them.
                    vec![TargetSpec::creature().exactly(Amount::X)],
                    Effect::seq(vec![
                        Effect::Tap(Objects::EachTarget),
                        Effect::doesnt_untap_during_next_untap_step(Objects::EachTarget, None),
                    ]),
                ),
        )
}
