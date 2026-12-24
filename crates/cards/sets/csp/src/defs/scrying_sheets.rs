use crate::helpers::*;
use crate::ids::SCRYING_SHEETS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Scrying Sheets: {T}: Add {C}.
// {1}{S}, {T}: Look at the top card of your library. If that card is snow, you may reveal it and put it into your hand. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::land(SCRYING_SHEETS, "Scrying Sheets")
        .with_supertype(Supertype::Snow)
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{S}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::LookAt {
                        what: top(),
                        player: PlayerRef::Controller,
                    },
                    Effect::when(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library().supertype(Supertype::Snow),
                        },
                        Effect::Optional {
                            effect: Box::new(Effect::seq(vec![
                                Effect::Reveal(top()),
                                Effect::ReturnToHand(top()),
                            ])),
                        },
                    ),
                ]),
            )
            .with_text("{1}{S}, {T}: Look at the top card of your library. If that card is snow, you may reveal it and put it into your hand."),
        )
}
