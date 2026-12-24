use crate::ids::WORLDS_WITHIN_WORLDS;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Worlds Within Worlds: Exile all creatures. Each player may put any number of creature cards from their hand onto the battlefield. Then put all cards exiled this way into their owners' hands. Exile Worlds Within Worlds.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WORLDS_WITHIN_WORLDS, "Worlds Within Worlds", "{5}{G}{U}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 607.2a: "exiled this way" is linked to this spell.
            Effect::ExileWithSource(Objects::Matching(ObjectFilter::creature())),
            // Rule 101.4: each player chooses in APNAP order, then the cards
            // are put onto the battlefield together, each under its owner's
            // (the chooser's) control.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: ObjectFilter::card_in_hand()
                        .with_type(Creature)
                        .owned_by(ControllerFilter::ThatPlayer),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }),
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: true,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
            Effect::ReturnToHand(Objects::ExiledWithThis),
            Effect::exile(Objects::This),
        ]),
    )
}
