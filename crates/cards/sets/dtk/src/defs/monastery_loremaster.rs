use crate::ids::MONASTERY_LOREMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Monastery Loremaster: Megamorph {5}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time for its megamorph cost and put a +1/+1 counter on it.)
// When this creature is turned face up, return target noncreature, nonland card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MONASTERY_LOREMASTER, "Monastery Loremaster", "{3}{U}", &["Djinn", "Wizard"], 3, 2)

    .with_ability(Ability::megamorph("{5}{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().not_type(CardType::Creature).not_type(CardType::Land),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature is turned face up, return target noncreature, nonland card from your graveyard to your hand."),
    )
}
