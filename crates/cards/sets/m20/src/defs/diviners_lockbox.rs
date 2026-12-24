use crate::helpers::*;
use crate::ids::DIVINERS_LOCKBOX;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Diviner's Lockbox: {1}, {T}: Choose a card name, then reveal the top card of your library. If that card has the chosen name, sacrifice this artifact and draw three cards. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::artifact(DIVINERS_LOCKBOX, "Diviner's Lockbox", "{4}").with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::CardName),
                // Rule 701.20a: revealing shows the card to every player.
                Effect::Reveal(top()),
                Effect::when(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().chosen_name(),
                    },
                    Effect::seq(vec![Effect::sacrifice(Objects::This), Effect::draw(3)]),
                ),
            ]),
        )
        .with_text("{1}, {T}: Choose a card name, then reveal the top card of your library. If that card has the chosen name, sacrifice this artifact and draw three cards. Activate only as a sorcery."),
    )
}
