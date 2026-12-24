use crate::helpers::*;
use crate::ids::SELECTIVE_ADAPTATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Selective Adaptation: Reveal the top seven cards of your library. Choose from among them a card with flying, a card with first strike, and so on for double strike, deathtouch, haste, hexproof, indestructible, lifelink, menace, reach, trample, and vigilance. Put one of the chosen cards onto the battlefield, the other chosen cards into your hand, and the rest into your graveyard.
pub fn card() -> CardDefinition {
    let chosen = || Objects::named("chosen");
    let revealed = || ObjectFilter::card_in_library().among(Objects::named("revealed"));
    let choose = |filter: ObjectFilter| Effect::choose_objects(PlayerRef::Controller, filter, 1);
    let mut steps = vec![Effect::reveal_top(Amount::Fixed(7)).named("revealed")];
    // Rule 608.2c: one keyword after the other, each card chosen for one of
    // them only (ruling). No player may leave out a keyword one of the other
    // revealed cards has.
    steps.push(choose(revealed().with_keyword(Keyword::Flying)).named("chosen"));
    for keyword in [
        Keyword::FirstStrike,
        Keyword::DoubleStrike,
        Keyword::Deathtouch,
        Keyword::Haste,
        Keyword::Hexproof,
        Keyword::Indestructible,
        Keyword::Lifelink,
        Keyword::Menace,
        Keyword::Reach,
        Keyword::Trample,
        Keyword::Vigilance,
    ] {
        steps.push(choose(revealed().other_than(chosen()).with_keyword(keyword)).joining("chosen"));
    }
    steps.extend([
        choose(ObjectFilter::card_in_library().among(chosen())).named("one"),
        Effect::put_onto_battlefield(Objects::named("one")),
        // The other chosen cards, still in the library, then the rest.
        Effect::ReturnToHand(Objects::Matching(
            ObjectFilter::card_in_library().among(chosen()),
        )),
        Effect::PutIntoGraveyard(Objects::Matching(revealed())),
    ]);
    CardDefinition::sorcery(SELECTIVE_ADAPTATION, "Selective Adaptation", "{4}{G}{G}")
        .spell(vec![], Effect::seq(steps))
}
