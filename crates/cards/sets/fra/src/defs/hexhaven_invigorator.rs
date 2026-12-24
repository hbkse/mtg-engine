use crate::ids::HEXHAVEN_INVIGORATOR;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect};
use mtg_engine_core::target::ObjectFilter;

// Hexhaven Invigorator: Vigilance
// Whenever this creature is dealt damage, you may search your library for up to that many land cards, put them onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HEXHAVEN_INVIGORATOR,
        "Hexhaven Invigorator",
        "{G}{G}{G}{G}",
        &["Chimera", "Horror"],
        6,
        6,
    )
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Search {
                    shuffle: true,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    max: Amount::EventAmount,
                    together: vec![],
                    destination: CardDestination::BattlefieldTapped,
                }),
            },
        )
        .with_text("Whenever this creature is dealt damage, you may search your library for up to that many land cards, put them onto the battlefield tapped, then shuffle."),
    )
}
