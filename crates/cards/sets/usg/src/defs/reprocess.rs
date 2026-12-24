use crate::ids::REPROCESS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Reprocess: Sacrifice any number of artifacts, creatures, and/or lands. Draw a card for each permanent sacrificed this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REPROCESS, "Reprocess", "{2}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: ObjectFilter::permanent()
                    .any_type(&[CardType::Artifact, CardType::Creature, CardType::Land])
                    .you_control(),
                count: Amount::Fixed(i32::MAX),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::named("sacrificed"),
            },
        ]),
    )
}
