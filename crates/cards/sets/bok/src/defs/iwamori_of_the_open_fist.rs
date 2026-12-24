use crate::ids::IWAMORI_OF_THE_OPEN_FIST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::card::Supertype;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Iwamori of the Open Fist: Trample
// When Iwamori enters, each opponent may put a legendary creature card from their hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IWAMORI_OF_THE_OPEN_FIST, "Iwamori of the Open Fist", "{2}{G}{G}", &["Human", "Monk"], 5, 5)
.legendary()
.with_keywords(&[Keyword::Trample])
.with_ability(Ability::when_enters(Effect::ForEachPlayer { players: PlayerRef::EachOpponent, effect: Box::new(Effect::ChooseCards {
    chooser: PlayerRef::ThatPlayer, from: CardSource::HandOf(PlayerRef::ThatPlayer),
    filter: ObjectFilter::card_in_hand().with_type(CardType::Creature).supertype(Supertype::Legendary),
    min: 0, max: 1, destination: CardDestination::Battlefield, rest: RestDestination::Stay, together: vec![] }) }).with_text("When Iwamori enters, each opponent may put a legendary creature card from their hand onto the battlefield."))
}
