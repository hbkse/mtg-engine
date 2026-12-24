use crate::helpers::*;
use crate::ids::KINNAN_BONDER_PRODIGY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kinnan, Bonder Prodigy: Whenever you tap a nonland permanent for mana, add one mana of any type that permanent produced.
// {5}{G}{U}: Look at the top five cards of your library. You may put a non-Human creature card from among them onto the battlefield. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KINNAN_BONDER_PRODIGY, "Kinnan, Bonder Prodigy", "{G}{U}", &["Human", "Druid"], 2, 2)
    .legendary()
    .with_ability(Ability::triggered(
        Trigger::TappedForMana(ObjectFilter::permanent().not_type(CardType::Land).you_control()),
        vec![],
        Effect::produce(ManaProduce::OneOfTypesProduced),
    )
    .with_text("Whenever you tap a nonland permanent for mana, add one mana of any type that permanent produced."))
    .with_ability(Ability::activated(
        vec![mana("{5}{G}{U}")],
        vec![],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::TopOfLibrary(5),
            filter: ObjectFilter::card_in_library().with_type(CardType::Creature).not_subtype("Human"),
            min: 0,
            max: 1,
            destination: CardDestination::Battlefield,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            together: vec![],
        },
    )
    .with_text("{5}{G}{U}: Look at the top five cards of your library. You may put a non-Human creature card from among them onto the battlefield. Put the rest on the bottom of your library in a random order."))
}
