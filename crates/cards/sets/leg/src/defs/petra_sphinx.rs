use crate::ids::PETRA_SPHINX;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Petra Sphinx: {T}: Target player chooses a card name, then reveals the top card of their library. If that card has the chosen name, that player puts it into their hand. If it doesn't, the player puts it into their graveyard.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Target(0),
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        PETRA_SPHINX,
        "Petra Sphinx",
        "{2}{W}{W}{W}",
        &["Sphinx"],
        3,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::ChosenBy {
                    chooser: PlayerRef::Target(0),
                    effect: Box::new(Effect::ChooseCardName(EnterChoiceKind::CardName)),
                },
                Effect::Reveal(top()),
                Effect::if_else(
                    Condition::Matches {
                        what: top(),
                        filter: ObjectFilter::card_in_library().chosen_name(),
                    },
                    Effect::ReturnToHand(top()),
                    Effect::PutIntoGraveyard(top()),
                ),
            ]),
        )
        .with_text("{T}: Target player chooses a card name, then reveals the top card of their library. If that card has the chosen name, that player puts it into their hand. If it doesn't, the player puts it into their graveyard."),
    )
}
