use crate::ids::NECROMANTIC_SELECTION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Necromantic Selection: Destroy all creatures, then return a creature card put into a graveyard this way to the battlefield under your control. It's a black Zombie in addition to its other colors and types. Exile Necromantic Selection.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        NECROMANTIC_SELECTION,
        "Necromantic Selection",
        "{4}{B}{B}{B}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(ObjectFilter::creature())).named("destroyed"),
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .among(Objects::named("destroyed")),
                1,
            )
            .named("chosen"),
            // Rule 611.2e: it's a black Zombie as it enters.
            Effect::EntersWith {
                what: Objects::named("chosen"),
                changes: CharacteristicChanges {
                    add_colors: vec![Color::Black],
                    add_subtypes: vec!["Zombie".into()],
                    ..Default::default()
                },
            },
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                under: Some(PlayerRef::Controller),
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
            Effect::exile(Objects::This),
        ]),
    )
}
