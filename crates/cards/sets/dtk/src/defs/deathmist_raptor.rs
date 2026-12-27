use crate::ids::DEATHMIST_RAPTOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mechanics::face_down::FaceDown;
use mtg_engine_core::target::*;

// Deathmist Raptor: Deathtouch
// Whenever a permanent you control is turned face up, you may return this card from your graveyard to the battlefield face up or face down.
// Megamorph {4}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEATHMIST_RAPTOR, "Deathmist Raptor", "{1}{G}{G}", &["Dinosaur", "Beast"], 3, 3)
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered_from_graveyard(
            Trigger::On(EventFilter::new(EventKind::TurnedFaceUp).object(ObjectFilter::permanent().you_control())),
            None,
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::put_onto_battlefield(Objects::This).worded("Face up"),
                    Effect::PutOntoBattlefieldFaceDown {
                        what: Objects::This,
                        face_down: FaceDown::Morph,
                        under: Some(PlayerRef::Controller),
                        tapped: false,
                    }.worded("Face down"),
                ])),
            },
        )
        .with_text("Whenever a permanent you control is turned face up, you may return this card from your graveyard to the battlefield face up or face down."),
    )
    .with_ability(Ability::megamorph("{4}{G}"))
}
