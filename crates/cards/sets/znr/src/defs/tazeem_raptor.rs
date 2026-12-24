use crate::ids::TAZEEM_RAPTOR;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Tazeem Raptor: Flying
// When this creature enters, you may return a land you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TAZEEM_RAPTOR, "Tazeem Raptor", "{2}{W}", &["Bird"], 2, 2)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                        1,
                    )
                    .named("chosen"),
                    Effect::ReturnToHand(Objects::named("chosen")),
                ])),
            })
            .with_text(
                "When this creature enters, you may return a land you control to its owner's hand.",
            ),
        )
}
